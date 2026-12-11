use crate::models::{
    CommandPreset, ProjectBookmark, SessionOutputEvent, SessionStateEvent, SessionStatus,
    TerminalSession,
};
use portable_pty::{ChildKiller, CommandBuilder, PtySize, native_pty_system};
use std::{
    collections::HashMap,
    io::{Read, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(windows)]
use std::process::Command;

#[cfg(windows)]
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

pub struct AppState {
    pub settings: Mutex<crate::models::NimboSettings>,
    pub sessions: Mutex<HashMap<String, ManagedSession>>,
    pub resource_monitor: crate::metrics::ResourceMonitor,
}

pub struct ManagedSession {
    pub session: TerminalSession,
    killer: Option<Box<dyn ChildKiller + Send + Sync>>,
    #[cfg(windows)]
    process_job: Option<OwnedHandle>,
    writer: Box<dyn Write + Send>,
    master: Box<dyn portable_pty::MasterPty + Send>,
    prompt_sequence: Arc<AtomicU64>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            settings: Mutex::new(crate::models::NimboSettings::default()),
            sessions: Mutex::new(HashMap::new()),
            resource_monitor: crate::metrics::ResourceMonitor::default(),
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn emit_state(
    app: &AppHandle,
    session_id: &str,
    status: SessionStatus,
    exit_code: Option<i32>,
    error: Option<String>,
) {
    let _ = app.emit(
        "session-state",
        SessionStateEvent {
            session_id: session_id.to_owned(),
            status,
            exit_code,
            error,
        },
    );
}

fn live(status: &SessionStatus) -> bool {
    !matches!(status, SessionStatus::Exited | SessionStatus::Failed)
}

fn terminate_process_tree(pid: u32) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let windows_dir = std::env::var_os("WINDIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"));
        let system_dir = windows_dir.join("System32");
        let pid_arg = pid.to_string();
        let output = Command::new(system_dir.join("taskkill.exe"))
            .args(["/PID", &pid_arg, "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|error| format!("无法终止终端进程树：{error}"))?;
        if output.status.success() {
            return Ok(());
        }

        // taskkill reports an error if the shell exited between the graceful
        // interrupt and escalation. Treat that as success only when tasklist
        // confirms the original session process is already gone.
        let process_list = Command::new(system_dir.join("tasklist.exe"))
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|error| format!("无法确认终端进程状态：{error}"))?;
        let pid_text = pid.to_string();
        let process_exists = String::from_utf8_lossy(&process_list.stdout)
            .split_whitespace()
            .any(|field| field == pid_text);
        if process_list.status.success() && !process_exists {
            return Ok(());
        }

        let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(if detail.is_empty() {
            format!("无法终止终端进程树（PID {pid}）")
        } else {
            format!("无法终止终端进程树（PID {pid}）：{detail}")
        })
    }

    #[cfg(unix)]
    {
        let process_group = -(pid as libc::pid_t);
        let result = unsafe { libc::kill(process_group, libc::SIGKILL) };
        if result == 0 {
            return Ok(());
        }
        let error = std::io::Error::last_os_error();
        if error.raw_os_error() == Some(libc::ESRCH) {
            Ok(())
        } else {
            Err(format!("无法终止终端进程组（PID {pid}）：{error}"))
        }
    }
}

#[cfg(windows)]
fn assign_process_job(pid: u32) -> Option<OwnedHandle> {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE},
        System::{
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
                SetInformationJobObject,
            },
            Threading::{OpenProcess, PROCESS_SET_QUOTA, PROCESS_TERMINATE},
        },
    };

    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return None;
        }

        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let configured = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        if configured == 0 {
            let _ = CloseHandle(job);
            return None;
        }

        let process = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, pid);
        if process.is_null() {
            let _ = CloseHandle(job);
            return None;
        }
        let assigned = AssignProcessToJobObject(job, process) != 0;
        let _ = CloseHandle(process);
        if !assigned {
            let _ = CloseHandle(job);
            return None;
        }

        Some(OwnedHandle::from_raw_handle(job as HANDLE))
    }
}

fn terminate_managed_tree(managed: &mut ManagedSession) -> Result<(), String> {
    #[cfg(windows)]
    if let Some(job) = managed.process_job.take() {
        use windows_sys::Win32::{Foundation::HANDLE, System::JobObjects::TerminateJobObject};

        unsafe {
            let _ = TerminateJobObject(job.as_raw_handle() as HANDLE, 1);
        }
        // The job is configured with KILL_ON_JOB_CLOSE, so closing its handle
        // also kills children that outlived their parent command process.
        drop(job);
        managed.killer = None;
        return Ok(());
    }

    if let Some(pid) = managed.session.pid {
        if let Err(error) = terminate_process_tree(pid) {
            if let Some(killer) = managed.killer.as_mut() {
                let _ = killer.kill();
                managed.killer = None;
            }
            return Err(error);
        }
        managed.killer = None;
        Ok(())
    } else if let Some(killer) = managed.killer.as_mut() {
        killer
            .kill()
            .map_err(|error| format!("无法终止终端进程：{error}"))?;
        managed.killer = None;
        Ok(())
    } else {
        Ok(())
    }
}

pub fn list_sessions(state: &AppState) -> Vec<TerminalSession> {
    state
        .sessions
        .lock()
        .map(|sessions| {
            sessions
                .values()
                .map(|value| value.session.clone())
                .collect()
        })
        .unwrap_or_default()
}

pub fn stop_all(app: &AppHandle, state: &AppState) {
    if let Ok(mut sessions) = state.sessions.lock() {
        for managed in sessions.values_mut() {
            if let Err(error) = terminate_managed_tree(managed) {
                eprintln!("Failed to stop terminal process tree: {error}");
            }
        }
    }
    let _ = app;
}

pub fn close_project_sessions(state: &AppState, project_id: &str) {
    if let Ok(mut sessions) = state.sessions.lock() {
        sessions.retain(|_, managed| {
            if managed.session.project_id == project_id {
                if let Err(error) = terminate_managed_tree(managed) {
                    eprintln!("Failed to stop terminal process tree: {error}");
                }
                false
            } else {
                true
            }
        });
    }
}

pub fn close_removed_command_sessions(state: &AppState, project: &ProjectBookmark) {
    if let Ok(mut sessions) = state.sessions.lock() {
        sessions.retain(|_, managed| {
            let removed = managed.session.project_id == project.id
                && !project
                    .commands
                    .iter()
                    .any(|command| command.id == managed.session.command_id);
            if removed {
                if let Err(error) = terminate_managed_tree(managed) {
                    eprintln!("Failed to stop terminal process tree: {error}");
                }
            }
            !removed
        });
    }
}

fn shell_builder(working_dir: &str, command: &CommandPreset) -> Result<CommandBuilder, String> {
    let mut builder = if cfg!(windows) {
        let mut cmd = CommandBuilder::new("cmd.exe");
        cmd.args(["/D", "/K", "chcp 65001 >NUL"]);
        // cmd's PROMPT expands the current directory while exposing standard OSC markers.
        cmd.env("PROMPT", "$E]633;A$E\\$P$E]633;B$E\\$G");
        cmd
    } else {
        let mut sh = CommandBuilder::new("/bin/bash");
        sh.args(["--noprofile", "--norc", "-i"]);
        sh.env("PS1", "\\[\\e]633;A\\a\\]\\w\\[\\e]633;B\\a\\]\\$ ");
        sh.env("TERM", "xterm-256color");
        sh
    };
    builder.cwd(working_dir);
    for (key, value) in &command.env {
        builder.env(key, value);
    }
    Ok(builder)
}

pub fn open(
    app: AppHandle,
    state: &AppState,
    project: ProjectBookmark,
    command: CommandPreset,
) -> Result<TerminalSession, String> {
    let working_dir = command.cwd.as_deref().unwrap_or(&project.path);
    if !Path::new(working_dir).is_dir() {
        return Err(format!("工作目录不存在：{working_dir}"));
    }
    let mut sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
    if let Some(existing) = sessions.values().find(|managed| {
        managed.session.project_id == project.id
            && managed.session.command_id == command.id
            && live(&managed.session.status)
    }) {
        return Ok(existing.session.clone());
    }

    sessions.retain(|_, managed| {
        managed.session.project_id != project.id
            || managed.session.command_id != command.id
            || live(&managed.session.status)
    });

    let session_id = uuid::Uuid::new_v4().to_string();
    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|error| format!("创建终端失败：{error}"))?;
    let builder = shell_builder(working_dir, &command)?;
    let child = pair
        .slave
        .spawn_command(builder)
        .map_err(|error| format!("启动终端失败：{error}"))?;
    let pid = child.process_id();
    let killer = child.clone_killer();
    #[cfg(windows)]
    let process_job = pid.and_then(assign_process_job);
    #[cfg(windows)]
    if pid.is_some() && process_job.is_none() {
        eprintln!(
            "Could not assign terminal process to a Windows job; taskkill will be used as fallback."
        );
    }
    let reader = pair
        .master
        .try_clone_reader()
        .map_err(|error| format!("读取终端失败：{error}"))?;
    let writer = pair
        .master
        .take_writer()
        .map_err(|error| format!("连接终端失败：{error}"))?;
    let prompt_sequence = Arc::new(AtomicU64::new(0));
    let session = TerminalSession {
        session_id: session_id.clone(),
        project_id: project.id,
        command_id: command.id,
        status: SessionStatus::Ready,
        pid,
        started_at: Some(now_ms()),
        exited_at: None,
        exit_code: None,
    };
    sessions.insert(
        session_id.clone(),
        ManagedSession {
            session: session.clone(),
            killer: Some(killer),
            #[cfg(windows)]
            process_job,
            writer,
            master: pair.master,
            prompt_sequence: prompt_sequence.clone(),
        },
    );

    let event_app = app.clone();
    let event_session = session_id.clone();
    let prompt_counter = prompt_sequence;
    std::thread::spawn(move || {
        let mut reader = reader;
        let mut buffer = [0_u8; 8192];
        let mut marker_buffer = Vec::new();
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => {
                    let bytes = &buffer[..count];
                    let _ = event_app.emit(
                        "session-output",
                        SessionOutputEvent {
                            session_id: event_session.clone(),
                            stream: "stdout".into(),
                            chunk: bytes.to_vec(),
                        },
                    );
                    marker_buffer.extend_from_slice(bytes);
                    if marker_buffer.len() > 128 {
                        marker_buffer.drain(..marker_buffer.len() - 64);
                    }
                    let prompt_markers = marker_buffer
                        .windows(7)
                        .filter(|window| *window == b"\x1b]633;A")
                        .count();
                    if prompt_markers > 0 {
                        prompt_counter.fetch_add(prompt_markers as u64, Ordering::Relaxed);
                        if let Ok(mut all) = event_app.state::<AppState>().sessions.lock() {
                            if let Some(managed) = all.get_mut(&event_session) {
                                if managed.session.status != SessionStatus::Ready {
                                    managed.session.status = SessionStatus::Ready;
                                    managed.session.exit_code = None;
                                    emit_state(
                                        &event_app,
                                        &event_session,
                                        SessionStatus::Ready,
                                        None,
                                        None,
                                    );
                                }
                            }
                        }
                    }
                    // Keep only a possible marker prefix so markers split across
                    // reads are recognized without matching an old marker again.
                    if marker_buffer.len() > 6 {
                        marker_buffer.drain(..marker_buffer.len() - 6);
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
    });

    let wait_app = app.clone();
    let wait_session = session_id.clone();
    std::thread::spawn(move || {
        let mut child = child;
        let result = child.wait();
        let (status, code, failure) = match result {
            Ok(exit) => (SessionStatus::Exited, Some(exit.exit_code() as i32), None),
            Err(error) => (SessionStatus::Failed, None, Some(error.to_string())),
        };
        if let Ok(mut all) = wait_app.state::<AppState>().sessions.lock() {
            if let Some(managed) = all.get_mut(&wait_session) {
                managed.session.status = status.clone();
                managed.session.exit_code = code;
                managed.session.exited_at = Some(now_ms());
                managed.killer = None;
            }
        }
        emit_state(&wait_app, &wait_session, status, code, failure);
    });
    Ok(session)
}

pub fn write(
    app: &AppHandle,
    state: &AppState,
    session_id: &str,
    data: &[u8],
) -> Result<(), String> {
    let mut sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
    let managed = sessions.get_mut(session_id).ok_or("找不到该会话")?;
    if !live(&managed.session.status) {
        return Err("终端已关闭，请重新启动".into());
    }
    managed
        .writer
        .write_all(data)
        .map_err(|error| format!("发送终端输入失败：{error}"))?;
    managed
        .writer
        .flush()
        .map_err(|error| format!("发送终端输入失败：{error}"))?;
    if data.contains(&b'\r') && managed.session.status != SessionStatus::Running {
        managed.session.status = SessionStatus::Running;
        managed.session.exit_code = None;
        emit_state(app, session_id, SessionStatus::Running, None, None);
    } else if data.contains(&3)
        && matches!(
            managed.session.status,
            SessionStatus::Running | SessionStatus::Starting
        )
    {
        managed.session.status = SessionStatus::Stopping;
        emit_state(app, session_id, SessionStatus::Stopping, None, None);
    }
    Ok(())
}

pub fn resize(state: &AppState, session_id: &str, rows: u16, cols: u16) -> Result<(), String> {
    let sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
    let managed = sessions.get(session_id).ok_or("找不到该会话")?;
    managed
        .master
        .resize(PtySize {
            rows: rows.max(1),
            cols: cols.max(1),
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|error| format!("调整终端尺寸失败：{error}"))
}

async fn terminate_session(
    app: &AppHandle,
    state: &AppState,
    session_id: &str,
) -> Result<(), String> {
    let (prompt_sequence, initial_status) = {
        let sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
        let managed = sessions.get(session_id).ok_or("找不到该会话")?;
        (
            managed.prompt_sequence.clone(),
            managed.session.status.clone(),
        )
    };

    let starting_prompt = prompt_sequence.load(Ordering::Relaxed);
    let command_is_active = matches!(
        initial_status,
        SessionStatus::Starting | SessionStatus::Running | SessionStatus::Stopping
    );
    if command_is_active {
        // Allow the command a brief graceful shutdown window, then terminate
        // the session job regardless of whether the shell prompt returned.
        let _ = write(app, state, session_id, &[3]);
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(1);
        loop {
            let status = {
                let sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
                sessions
                    .get(session_id)
                    .map(|managed| managed.session.status.clone())
                    .ok_or("终端会话已关闭")?
            };
            if prompt_sequence.load(Ordering::Relaxed) != starting_prompt
                && status == SessionStatus::Ready
            {
                break;
            }
            if matches!(status, SessionStatus::Exited | SessionStatus::Failed) {
                break;
            }
            if tokio::time::Instant::now() >= deadline {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
    }

    let mut sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
    let managed = sessions.get_mut(session_id).ok_or("找不到该会话")?;
    terminate_managed_tree(managed)?;
    sessions.remove(session_id);
    Ok(())
}

pub async fn stop(
    app: &AppHandle,
    state: &AppState,
    session_id: &str,
    project: ProjectBookmark,
    command: CommandPreset,
) -> Result<TerminalSession, String> {
    terminate_session(app, state, session_id).await?;
    open(app.clone(), state, project, command)
}

pub fn start_command(
    app: &AppHandle,
    state: &AppState,
    session_id: &str,
    command: &CommandPreset,
) -> Result<(), String> {
    if command.command_line.trim().is_empty() {
        return Err("启动命令不能为空".into());
    }
    {
        let sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
        if sessions
            .get(session_id)
            .is_some_and(|managed| managed.session.status == SessionStatus::Running)
        {
            return Err("已有命令正在运行".into());
        }
    }
    let mut bytes = command.command_line.as_bytes().to_vec();
    bytes.push(b'\r');
    write(app, state, session_id, &bytes)
}

pub async fn restart_command(
    app: AppHandle,
    state: &AppState,
    session_id: &str,
    project: ProjectBookmark,
    command: &CommandPreset,
) -> Result<TerminalSession, String> {
    terminate_session(&app, state, session_id).await?;
    let active_session = open(app.clone(), state, project, command.clone())?;
    start_command(&app, state, &active_session.session_id, command)?;
    let sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
    sessions
        .get(&active_session.session_id)
        .map(|managed| managed.session.clone())
        .ok_or_else(|| "找不到该会话".into())
}

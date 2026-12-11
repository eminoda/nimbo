use crate::{
    editors::{self, EditorId, InstalledEditor},
    git::{self, GitBranchInfo},
    metrics::AppResourceUsage,
    models::{
        CommandPreset, NimboSettings, PackageScript, PackageScripts, ProjectBookmark,
        SessionStatus, TerminalSession,
    },
    process::{self, AppState},
    storage,
};
use std::{collections::HashSet, path::PathBuf};
use tauri::{AppHandle, State};

fn package_manager(
    project_path: &std::path::Path,
    package_json: &serde_json::Value,
) -> &'static str {
    if let Some(value) = package_json
        .get("packageManager")
        .and_then(serde_json::Value::as_str)
    {
        let manager = value.split('@').next().unwrap_or_default();
        if matches!(manager, "npm" | "pnpm" | "yarn" | "bun") {
            return match manager {
                "pnpm" => "pnpm",
                "yarn" => "yarn",
                "bun" => "bun",
                _ => "npm",
            };
        }
    }
    if project_path.join("pnpm-lock.yaml").is_file() {
        "pnpm"
    } else if project_path.join("yarn.lock").is_file() {
        "yarn"
    } else if project_path.join("bun.lock").is_file() || project_path.join("bun.lockb").is_file() {
        "bun"
    } else {
        "npm"
    }
}

#[tauri::command]
pub fn get_app_resource_usage(state: State<'_, AppState>) -> AppResourceUsage {
    state.resource_monitor.snapshot()
}

fn is_safe_script_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.' | ':')
        })
}

fn persist_settings(
    app: &AppHandle,
    current: &mut NimboSettings,
    update: impl FnOnce(&mut NimboSettings),
) -> Result<(), String> {
    let mut next = current.clone();
    update(&mut next);
    storage::save(app, &next)?;
    *current = next;
    Ok(())
}

#[tauri::command]
pub fn load_settings(state: State<'_, AppState>) -> Result<NimboSettings, String> {
    state
        .settings
        .lock()
        .map(|settings| settings.clone())
        .map_err(|_| "配置不可用".into())
}

#[tauri::command]
pub fn settings_file_path(app: AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    let path = storage::settings_path(&app)?;
    if !path.exists() {
        let settings = state.settings.lock().map_err(|_| "配置不可用")?.clone();
        storage::save(&app, &settings)?;
    }
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn list_package_scripts(
    state: State<'_, AppState>,
    project_id: String,
) -> Result<PackageScripts, String> {
    let project_path = {
        let settings = state.settings.lock().map_err(|_| "配置不可用")?;
        settings
            .projects
            .iter()
            .find(|project| project.id == project_id)
            .map(|project| std::path::PathBuf::from(&project.path))
            .ok_or("项目不存在")?
    };
    let manifest_path = project_path.join("package.json");
    let contents = std::fs::read_to_string(&manifest_path)
        .map_err(|_| "项目目录下没有可读取的 package.json".to_string())?;
    let manifest: serde_json::Value = serde_json::from_str(&contents)
        .map_err(|error| format!("package.json 格式无效：{error}"))?;
    let manager = package_manager(&project_path, &manifest);
    let mut scripts = manifest
        .get("scripts")
        .and_then(serde_json::Value::as_object)
        .into_iter()
        .flat_map(|entries| entries.iter())
        .filter_map(|(name, script)| {
            if !is_safe_script_name(name) {
                return None;
            }
            let script = script.as_str()?.to_owned();
            let command_line = match manager {
                "npm" => format!("npm run {name}"),
                "pnpm" => format!("pnpm run {name}"),
                "yarn" => format!("yarn run {name}"),
                "bun" => format!("bun run {name}"),
                _ => unreachable!(),
            };
            Some(PackageScript {
                name: name.clone(),
                script,
                command_line,
            })
        })
        .collect::<Vec<_>>();
    scripts.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(PackageScripts {
        package_manager: manager.to_string(),
        scripts,
    })
}

fn project_path(state: &AppState, project_id: &str) -> Result<PathBuf, String> {
    let settings = state.settings.lock().map_err(|_| "配置不可用")?;
    settings
        .projects
        .iter()
        .find(|project| project.id == project_id)
        .map(|project| PathBuf::from(&project.path))
        .ok_or_else(|| "项目不存在".to_string())
}

#[tauri::command]
pub fn list_project_branches(
    state: State<'_, AppState>,
    project_id: String,
) -> Result<GitBranchInfo, String> {
    let path = project_path(&state, &project_id)?;
    git::branch_info(&path)
}

#[tauri::command]
pub fn get_current_branch(
    state: State<'_, AppState>,
    project_id: String,
) -> Result<git::GitBranchSummary, String> {
    let path = project_path(&state, &project_id)?;
    git::current_branch(&path)
}

#[tauri::command]
pub fn list_installed_editors() -> Result<Vec<InstalledEditor>, String> {
    editors::list_installed()
}

#[tauri::command]
pub fn open_project_in_editor(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    editor_id: EditorId,
) -> Result<(), String> {
    let path = project_path(&state, &project_id)?;
    editors::open_project(&app, editor_id, &path)
}

#[tauri::command]
pub fn switch_project_branch(
    state: State<'_, AppState>,
    project_id: String,
    branch_name: String,
) -> Result<GitBranchInfo, String> {
    if branch_name.trim().is_empty() {
        return Err("请选择一个分支".into());
    }

    let sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
    if sessions.values().any(|managed| {
        managed.session.project_id == project_id
            && matches!(
                managed.session.status,
                SessionStatus::Starting | SessionStatus::Running | SessionStatus::Stopping
            )
    }) {
        return Err("请先停止此项目中的运行命令，再切换分支。".into());
    }

    let path = project_path(&state, &project_id)?;
    let current = git::branch_info(&path)?;
    if !current
        .local_branches
        .iter()
        .any(|branch| branch == &branch_name)
    {
        return Err(format!("本地分支不存在：{branch_name}"));
    }
    git::switch_branch(&path, &branch_name)?;
    git::branch_info(&path)
}

#[tauri::command]
pub fn save_project(
    app: AppHandle,
    state: State<'_, AppState>,
    project: ProjectBookmark,
) -> Result<(), String> {
    if project.name.trim().is_empty() {
        return Err("项目名称不能为空".into());
    }
    if !std::path::Path::new(&project.path).is_dir() {
        return Err("所选项目目录不存在".into());
    }
    let sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
    let mut settings = state.settings.lock().map_err(|_| "配置不可用")?;
    let path_changed = settings
        .projects
        .iter()
        .find(|existing| existing.id == project.id)
        .is_some_and(|existing| existing.path != project.path);
    let has_running_sessions = sessions.values().any(|managed| {
        managed.session.project_id == project.id
            && matches!(
                managed.session.status,
                SessionStatus::Starting | SessionStatus::Running | SessionStatus::Stopping
            )
    });
    if path_changed && has_running_sessions {
        return Err("请先停止该项目中的运行命令，再修改项目目录".into());
    }
    if sessions.values().any(|managed| {
        managed.session.project_id == project.id
            && matches!(
                managed.session.status,
                SessionStatus::Starting | SessionStatus::Running | SessionStatus::Stopping
            )
            && !project
                .commands
                .iter()
                .any(|command| command.id == managed.session.command_id)
    }) {
        return Err("项目仍有运行中的命令，请先停止后再删除".into());
    }
    let previous_name = settings
        .projects
        .iter()
        .find(|item| item.id == project.id)
        .map(|item| item.name.as_str());
    let new_name_length = project.name.trim().chars().count();
    if previous_name != Some(project.name.as_str()) && !(2..=16).contains(&new_name_length) {
        return Err("项目名称需为 2–16 个字符".into());
    }
    let previous_initials = settings
        .projects
        .iter()
        .find(|item| item.id == project.id)
        .and_then(|item| item.initials.as_deref());
    if let Some(initials) = project
        .initials
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let initials_length = initials.chars().count();
        let keeps_legacy_initials = previous_initials == Some(initials) && initials_length < 2;
        if !(2..=12).contains(&initials_length) && !keeps_legacy_initials {
            return Err("侧栏名称需为 2–12 个字符".into());
        }
    }
    let mut next = settings.clone();
    if let Some(existing) = next.projects.iter_mut().find(|item| item.id == project.id) {
        *existing = project.clone();
    } else {
        next.project_order.push(project.id.clone());
        next.projects.push(project.clone());
    }
    next.selected_project_id = Some(project.id.clone());
    let selected_is_valid = next
        .selected_command_by_project
        .get(&project.id)
        .is_some_and(|selected| {
            project
                .commands
                .iter()
                .any(|command| &command.id == selected)
        });
    if !selected_is_valid {
        if let Some(command) = project.commands.first() {
            next.selected_command_by_project
                .insert(project.id.clone(), command.id.clone());
        } else {
            next.selected_command_by_project.remove(&project.id);
        }
    }
    storage::save(&app, &next)?;
    *settings = next;
    drop(settings);
    drop(sessions);
    if path_changed {
        process::close_project_sessions(&state, &project.id);
    } else {
        process::close_removed_command_sessions(&state, &project);
    }
    Ok(())
}

#[tauri::command]
pub fn delete_project(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
) -> Result<(), String> {
    let sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
    if sessions.values().any(|managed| {
        managed.session.project_id == project_id
            && matches!(
                managed.session.status,
                SessionStatus::Starting | SessionStatus::Running | SessionStatus::Stopping
            )
    }) {
        return Err("项目仍有运行中的命令，请先停止后再删除".into());
    }
    let mut settings = state.settings.lock().map_err(|_| "配置不可用")?;
    persist_settings(&app, &mut settings, |next| {
        next.projects.retain(|project| project.id != project_id);
        next.project_order.retain(|id| id != &project_id);
        next.selected_command_by_project.remove(&project_id);
        if next.selected_project_id.as_deref() == Some(&project_id) {
            next.selected_project_id = next.project_order.first().cloned();
        }
    })?;
    drop(settings);
    drop(sessions);
    process::close_project_sessions(&state, &project_id);
    Ok(())
}

#[tauri::command]
pub fn select_project(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|_| "配置不可用")?;
    if !settings
        .projects
        .iter()
        .any(|project| project.id == project_id)
    {
        return Err("项目不存在".into());
    }
    persist_settings(&app, &mut settings, |next| {
        next.selected_project_id = Some(project_id)
    })
}

#[tauri::command]
pub fn reorder_projects(
    app: AppHandle,
    state: State<'_, AppState>,
    project_order: Vec<String>,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|_| "配置不可用")?;
    let known_projects = settings
        .projects
        .iter()
        .map(|project| project.id.clone())
        .collect::<HashSet<_>>();
    let requested_projects = project_order.iter().cloned().collect::<HashSet<_>>();
    if project_order.len() != known_projects.len() || requested_projects != known_projects {
        return Err("项目顺序无效，请刷新后重试".into());
    }
    persist_settings(&app, &mut settings, |next| {
        next.project_order = project_order
    })
}

#[tauri::command]
pub fn select_command(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    command_id: String,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|_| "配置不可用")?;
    let valid = settings
        .projects
        .iter()
        .find(|project| project.id == project_id)
        .is_some_and(|project| {
            project
                .commands
                .iter()
                .any(|command| command.id == command_id)
        });
    if !valid {
        return Err("命令不存在".into());
    }
    persist_settings(&app, &mut settings, |next| {
        next.selected_command_by_project
            .insert(project_id, command_id);
    })
}

#[tauri::command]
pub fn set_close_to_tray(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|_| "配置不可用")?;
    persist_settings(&app, &mut settings, |next| next.close_to_tray = enabled)
}

#[tauri::command]
pub fn set_locale(
    app: AppHandle,
    state: State<'_, AppState>,
    locale: String,
) -> Result<(), String> {
    if locale != "zh-CN" && locale != "en-US" {
        return Err("Unsupported locale".into());
    }
    let mut settings = state.settings.lock().map_err(|_| "配置不可用")?;
    let menu = crate::tray_menu(&app, &locale).map_err(|error| error.to_string())?;
    let previous_locale = settings.locale.clone();
    persist_settings(&app, &mut settings, |next| next.locale = locale)?;
    if let Some(tray) = app.tray_by_id("nimbo-tray") {
        if let Err(error) = tray.set_menu(Some(menu)) {
            let _ = persist_settings(&app, &mut settings, |next| next.locale = previous_locale);
            return Err(error.to_string());
        }
    }
    Ok(())
}

#[tauri::command]
pub fn list_sessions(state: State<'_, AppState>) -> Vec<TerminalSession> {
    process::list_sessions(&state)
}

fn find_project_command(
    settings: &NimboSettings,
    project_id: &str,
    command_id: &str,
) -> Result<(ProjectBookmark, crate::models::CommandPreset), String> {
    let project = settings
        .projects
        .iter()
        .find(|project| project.id == project_id)
        .cloned()
        .ok_or("项目不存在")?;
    let command = project
        .commands
        .iter()
        .find(|command| command.id == command_id)
        .cloned()
        .ok_or("命令不存在")?;
    Ok((project, command))
}

fn find_session_project_command(
    state: &AppState,
    session_id: &str,
) -> Result<(ProjectBookmark, CommandPreset), String> {
    let (project_id, command_id) = {
        let sessions = state.sessions.lock().map_err(|_| "会话状态不可用")?;
        let session = sessions
            .get(session_id)
            .map(|managed| &managed.session)
            .ok_or("找不到该会话")?;
        (session.project_id.clone(), session.command_id.clone())
    };
    let settings = state.settings.lock().map_err(|_| "配置不可用")?;
    find_project_command(&settings, &project_id, &command_id)
}

#[tauri::command]
pub fn start_command(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    command_id: String,
) -> Result<TerminalSession, String> {
    let (project, command) = {
        let settings = state.settings.lock().map_err(|_| "配置不可用")?;
        find_project_command(&settings, &project_id, &command_id)?
    };
    let session = process::open(app.clone(), &state, project, command.clone())?;
    process::start_command(&app, &state, &session.session_id, &command)?;
    Ok(session)
}

#[tauri::command]
pub fn open_terminal(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    command_id: String,
) -> Result<TerminalSession, String> {
    let (project, command) = {
        let settings = state.settings.lock().map_err(|_| "配置不可用")?;
        find_project_command(&settings, &project_id, &command_id)?
    };
    process::open(app, &state, project, command)
}

#[tauri::command]
pub fn write_terminal(
    app: AppHandle,
    state: State<'_, AppState>,
    session_id: String,
    data: Vec<u8>,
) -> Result<(), String> {
    process::write(&app, &state, &session_id, &data)
}

#[tauri::command]
pub fn resize_terminal(
    state: State<'_, AppState>,
    session_id: String,
    rows: u16,
    cols: u16,
) -> Result<(), String> {
    process::resize(&state, &session_id, rows, cols)
}

#[tauri::command]
pub async fn stop_session(
    app: AppHandle,
    state: State<'_, AppState>,
    session_id: String,
) -> Result<TerminalSession, String> {
    let (project, command) = find_session_project_command(&state, &session_id)?;
    process::stop(&app, &state, &session_id, project, command).await
}

#[tauri::command]
pub async fn reload_session(
    app: AppHandle,
    state: State<'_, AppState>,
    session_id: String,
) -> Result<TerminalSession, String> {
    let (project, command) = find_session_project_command(&state, &session_id)?;
    process::restart_command(app, &state, &session_id, project, &command).await
}

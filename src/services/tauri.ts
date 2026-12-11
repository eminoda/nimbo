import { invoke } from '@tauri-apps/api/core'
import type { NimboSettings, PackageScripts, ProjectBookmark } from '@/types/project'
import type { TerminalSession } from '@/types/session'
import type { GitBranchInfo, GitBranchSummary } from '@/types/git'
import type { AppResourceUsage } from '@/types/metrics'
import type { EditorId, InstalledEditor } from '@/types/editor'

export const nimboApi = {
  loadSettings: () => invoke<NimboSettings>('load_settings'),
  settingsFilePath: () => invoke<string>('settings_file_path'),
  listPackageScripts: (projectId: string) =>
    invoke<PackageScripts>('list_package_scripts', { projectId }),
  listProjectBranches: (projectId: string) =>
    invoke<GitBranchInfo>('list_project_branches', { projectId }),
  getCurrentBranch: (projectId: string) =>
    invoke<GitBranchSummary>('get_current_branch', { projectId }),
  getAppResourceUsage: () => invoke<AppResourceUsage>('get_app_resource_usage'),
  switchProjectBranch: (projectId: string, branchName: string) =>
    invoke<GitBranchInfo>('switch_project_branch', { projectId, branchName }),
  listInstalledEditors: () => invoke<InstalledEditor[]>('list_installed_editors'),
  openProjectInEditor: (projectId: string, editorId: EditorId) =>
    invoke<void>('open_project_in_editor', { projectId, editorId }),
  saveProject: (project: ProjectBookmark) => invoke<void>('save_project', { project }),
  deleteProject: (projectId: string) => invoke<void>('delete_project', { projectId }),
  selectProject: (projectId: string) => invoke<void>('select_project', { projectId }),
  reorderProjects: (projectOrder: string[]) => invoke<void>('reorder_projects', { projectOrder }),
  selectCommand: (projectId: string, commandId: string) =>
    invoke<void>('select_command', { projectId, commandId }),
  setCloseToTray: (enabled: boolean) => invoke<void>('set_close_to_tray', { enabled }),
  setLocale: (locale: 'zh-CN' | 'en-US') => invoke<void>('set_locale', { locale }),
  listSessions: () => invoke<TerminalSession[]>('list_sessions'),
  startCommand: (projectId: string, commandId: string) =>
    invoke<TerminalSession>('start_command', { projectId, commandId }),
  openTerminal: (projectId: string, commandId: string) =>
    invoke<TerminalSession>('open_terminal', { projectId, commandId }),
  writeTerminal: (sessionId: string, data: number[]) =>
    invoke<void>('write_terminal', { sessionId, data }),
  resizeTerminal: (sessionId: string, rows: number, cols: number) =>
    invoke<void>('resize_terminal', { sessionId, rows, cols }),
  stopSession: (sessionId: string) => invoke<TerminalSession>('stop_session', { sessionId }),
  reloadSession: (sessionId: string) =>
    invoke<TerminalSession>('reload_session', { sessionId }),
}

import { i18n } from '@/i18n'

const knownErrors: Record<string, string> = {
  '配置不可用': 'errors.configurationUnavailable',
  '会话状态不可用': 'errors.sessionUnavailable',
  '项目不存在': 'errors.projectNotFound',
  '命令不存在': 'errors.commandNotFound',
  '找不到该会话': 'errors.sessionNotFound',
  '终端已关闭，请重新启动': 'errors.terminalClosed',
  '终端会话已关闭': 'errors.terminalSessionClosed',
  '启动命令不能为空': 'errors.emptyCommand',
  '已有命令正在运行': 'errors.alreadyRunning',
  '请选择一个分支': 'errors.selectBranch',
  '项目名称不能为空': 'errors.projectNameEmpty',
  '所选项目目录不存在': 'errors.projectPathMissing',
  '项目仍有运行中的命令，请先停止后再删除': 'errors.projectRunning',
  '项目顺序无效，请刷新后重试': 'errors.invalidOrder',
  '项目目录下没有可读取的 package.json': 'errors.packageMissing',
  '请先停止此项目中的运行命令，再切换分支。': 'errors.stopBeforeSwitch',
  '项目目录不存在，请先检查项目配置。': 'errors.projectFolderInvalid',
  '未检测到 Codex 桌面客户端，请重新扫描。': 'errors.codexMissing',
  '未检测到 VS Code，请重新扫描。': 'errors.vscodeMissing',
  '未检测到 Cursor，请重新扫描。': 'errors.cursorMissing',
  'IDE 启动目前仅支持 Windows。': 'errors.ideWindowsOnly',
  '无法读取 Windows 已安装应用列表': 'errors.windowsAppsUnreadable',
  '配置目录无效': 'errors.configFolderInvalid',
  '项目名称需为 2–16 个字符': 'errors.projectNameLength',
  '侧栏名称需为 2–12 个字符': 'errors.initialsLength',
  '请先停止该项目中的运行命令，再修改项目目录': 'errors.stopBeforePathChange',
}

const errorPrefixes: Array<[string, string, string?]> = [
  ['package.json 格式无效：', 'errors.invalidPackageJson', 'detail'],
  ['本地分支不存在：', 'errors.branchMissing', 'branch'],
  ['无法打开 Codex：', 'errors.codexOpenFailed', 'detail'],
  ['无法打开 VS Code：', 'errors.vscodeOpenFailed', 'detail'],
  ['无法打开 Cursor：', 'errors.cursorOpenFailed', 'detail'],
  ['无法检测 Codex 桌面客户端：', 'errors.detectCodexFailed', 'detail'],
  ['无法启动 Git：', 'errors.gitStartFailed', 'detail'],
  ['Git 命令失败（状态码 ', 'errors.gitFailed', 'detail'],
  ['无法终止终端进程：', 'errors.processStopFailed', 'detail'],
  ['无法终止终端进程树：', 'errors.processTreeStopFailed', 'detail'],
  ['工作目录不存在：', 'errors.workingDirectoryMissing', 'detail'],
  ['创建终端失败：', 'errors.terminalCreateFailed', 'detail'],
  ['启动终端失败：', 'errors.terminalStartFailed', 'detail'],
  ['读取终端失败：', 'errors.terminalReadFailed', 'detail'],
  ['连接终端失败：', 'errors.terminalConnectFailed', 'detail'],
  ['发送终端输入失败：', 'errors.terminalInputFailed', 'detail'],
  ['调整终端尺寸失败：', 'errors.terminalResizeFailed', 'detail'],
  ['配置文件无法读取：', 'errors.configReadFailed', 'detail'],
  ['无法确认终端进程状态：', 'errors.processStatusFailed', 'detail'],
]

/** Translate known app-authored errors while retaining OS, Git, and process diagnostics verbatim. */
export function localizeError(error: unknown): string {
  const message = error instanceof Error ? error.message : String(error)
  const key = knownErrors[message]
  if (key) return i18n.global.t(key)
  const processTree = message.match(/^无法终止终端进程树（PID (\d+)）(?::\s*(.*))?$/)
  if (processTree) {
    return processTree[2]
      ? i18n.global.t('errors.processTreeStopFailed', { detail: processTree[2] })
      : i18n.global.t('errors.processTreePidFailed', { detail: processTree[1] })
  }
  const processGroup = message.match(/^无法终止终端进程组（PID (\d+)）：(.*)$/)
  if (processGroup) return i18n.global.t('errors.processGroupFailed', { pid: processGroup[1], detail: processGroup[2] })
  const prefix = errorPrefixes.find(([text]) => message.startsWith(text))
  if (!prefix) return message
  const [, translationKey, parameter = 'detail'] = prefix
  let detail = message.slice(prefix[0].length)
  if (translationKey === 'errors.gitFailed') detail = detail.replace(/\)$/, '')
  return i18n.global.t(translationKey, { [parameter]: detail })
}

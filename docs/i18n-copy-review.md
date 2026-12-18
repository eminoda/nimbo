# 中英文界面文案核对

默认语言为简体中文（`zh-CN`），英文资源为 `en-US`。下表列出应用界面固定文案；项目名、用户配置的命令名/命令行、目录路径、Git 分支名和终端输出会保留原始内容。

如需修改用词，以本表对应的资源键为准，同步修改 `src/locales/zh-CN.json` 与 `src/locales/en-US.json`。

| 资源键 | 简体中文 | English |
| --- | --- | --- |
| `branch.current` | 当前分支 | Current branch |
| `branch.currentTitle` | 当前分支：{branch} | Current branch: {branch} |
| `branch.detached` | HEAD 分离状态 | Detached HEAD |
| `branch.loading` | 正在读取分支… | Loading branches… |
| `branch.loadingCurrent` | 读取中… | Loading… |
| `branch.local` | 本地分支 | Local branches |
| `branch.noBranches` | 此目录没有可用的本地 Git 分支 | No local Git branches are available in this folder |
| `branch.noMatch` | 没有匹配的本地分支 | No matching local branches |
| `branch.refresh` | 刷新 | Refresh |
| `branch.search` | 搜索本地分支… | Search local branches… |
| `branch.stopToSwitch` | 请先停止此项目中的运行命令，再切换分支 | Stop this project's running commands before switching branches |
| `branch.stopToSwitchNotice` | 请先停止此项目中的运行命令，再切换分支。 | Stop this project's running commands before switching branches. |
| `branch.switching` | 切换中 | Switching |
| `branch.unavailable` | Git 不可用 | Git unavailable |
| `branch.worktree` | 已在其他 worktree 中检出 | Checked out in another worktree |
| `commandEditor.addTitle` | 添加命令 | Add command |
| `commandEditor.advanced` | 高级选项 | Advanced options |
| `commandEditor.cwd` | 工作目录 | Working directory |
| `commandEditor.cwdDefault` | 默认使用项目目录 | Defaults to the project folder |
| `commandEditor.editTitle` | 编辑命令 | Edit command |
| `commandEditor.enterCommand` | 请输入要运行的命令 | Enter a command to run |
| `commandEditor.enterName` | 请输入命令名称 | Enter a command name |
| `commandEditor.env` | 环境变量 | Environment variables |
| `commandEditor.envHint` | 每行一个 KEY=value | One KEY=value pair per line |
| `commandEditor.invalidEnv` | 环境变量格式无效：{row} | Invalid environment variable format: {row} |
| `commandEditor.line` | 启动命令 | Command |
| `commandEditor.linePlaceholder` | 例如 pnpm run dev | e.g. pnpm run dev |
| `commandEditor.manualHint` | 也可以在下方手动填写命令。 | You can also enter a command manually below. |
| `commandEditor.name` | 命令名称 | Command name |
| `commandEditor.namePlaceholder` | 例如 dev | e.g. dev |
| `commandEditor.noScripts` | 没有找到项目脚本 | No project scripts found |
| `commandEditor.pickScript` | 选择启动脚本 | Choose a startup script |
| `commandEditor.rescanScripts` | 重新扫描 scripts | Rescan scripts |
| `commandEditor.save` | 保存命令 | Save command |
| `commandEditor.scripts` | package.json 脚本 | package.json scripts |
| `commandEditor.selectScript` | 选择项目脚本 | Choose a project script |
| `common.add` | 添加 | Add |
| `common.cancel` | 取消 | Cancel |
| `common.choose` | 选择 | Choose |
| `common.close` | 关闭 | Close |
| `common.command` | 命令 | Command |
| `common.delete` | 删除 | Delete |
| `common.edit` | 编辑 | Edit |
| `common.loading` | 正在读取… | Loading… |
| `common.open` | 打开 | Open |
| `common.project` | 项目 | Project |
| `common.refresh` | 刷新 | Refresh |
| `common.remove` | 移除 | Remove |
| `common.save` | 保存 | Save |
| `common.settings` | 设置 | Settings |
| `common.unknown` | 未知 | Unknown |
| `confirm.deleteCommand` | 删除命令“{name}”？ | Delete command “{name}”? |
| `confirm.deleteProject` | 删除“{name}”书签？本地文件夹不会被删除。 | Delete the “{name}” project bookmark? The local folder will not be deleted. |
| `confirm.stopCommandBeforeDelete` | 请先停止此命令，再删除它。 | Stop this command before deleting it. |
| `confirm.stopProjectBeforeDelete` | 请先停止此项目中的运行命令，再删除项目。 | Stop this project's running commands before deleting it. |
| `dock.addProject` | 添加项目 | Add project |
| `dock.chooseIde` | 选择 IDE | Choose an IDE |
| `dock.compact` | 紧凑项目栏 | Compact project dock |
| `dock.compactMode` | 缩小为置顶侧栏 | Compact always-on-top dock |
| `dock.deleteProject` | 删除项目 | Delete project |
| `dock.detectFailed` | 检测失败：{error} | Detection failed: {error} |
| `dock.detectingIde` | 正在检测 IDE… | Detecting IDEs… |
| `dock.editProject` | 编辑项目 | Edit project |
| `dock.expand` | 展开完整面板 | Expand full panel |
| `dock.noIde` | 未检测到 IDE | No IDE detected |
| `dock.openInIde` | 在 IDE 中打开 | Open in IDE |
| `dock.projectMenu` | 项目菜单 {name} | Project menu for {name} |
| `dock.projects` | 项目 | Projects |
| `dock.rescan` | 重新扫描 | Scan again |
| `dock.settings` | 设置 | Settings |
| `errors.alreadyRunning` | 已有命令正在运行 | A command is already running |
| `errors.branchMissing` | 本地分支不存在：{branch} | Local branch not found: {branch} |
| `errors.codexMissing` | 未检测到 Codex 桌面客户端，请重新扫描。 | Codex desktop app was not detected. Scan again. |
| `errors.codexOpenFailed` | 无法打开 Codex：{detail} | Could not open Codex: {detail} |
| `errors.commandNotFound` | 命令不存在 | Command not found |
| `errors.configFolderInvalid` | 配置目录无效 | Invalid settings folder |
| `errors.configReadFailed` | 配置文件无法读取：{detail} | Could not read settings file: {detail} |
| `errors.configurationUnavailable` | 配置不可用 | Configuration unavailable |
| `errors.cursorMissing` | 未检测到 Cursor，请重新扫描。 | Cursor was not detected. Scan again. |
| `errors.cursorOpenFailed` | 无法打开 Cursor：{detail} | Could not open Cursor: {detail} |
| `errors.detectCodexFailed` | 无法检测 Codex 桌面客户端：{detail} | Could not detect the Codex desktop app: {detail} |
| `errors.emptyCommand` | 启动命令不能为空 | Startup command cannot be empty |
| `errors.gitFailed` | Git 命令失败（状态码 {detail}） | Git command failed (exit code {detail}) |
| `errors.gitStartFailed` | 无法启动 Git：{detail} | Could not start Git: {detail} |
| `errors.ideWindowsOnly` | IDE 启动目前仅支持 Windows。 | Opening IDEs is currently supported on Windows only. |
| `errors.initialsLength` | 侧栏名称需为 2–12 个字符 | Sidebar label must be 2–12 characters |
| `errors.invalidOrder` | 项目顺序无效，请刷新后重试 | Project order is invalid. Refresh and try again. |
| `errors.invalidPackageJson` | package.json 格式无效：{detail} | Invalid package.json: {detail} |
| `errors.packageMissing` | 项目目录下没有可读取的 package.json | No readable package.json was found in the project folder |
| `errors.processGroupFailed` | 无法终止终端进程组（PID {detail}）：{detail} | Could not stop terminal process group (PID {pid}): {detail} |
| `errors.processStatusFailed` | 无法确认终端进程状态：{detail} | Could not confirm terminal process status: {detail} |
| `errors.processStopFailed` | 无法终止终端进程：{detail} | Could not stop terminal process: {detail} |
| `errors.processTreePidFailed` | 无法终止终端进程树（PID {detail}） | Could not stop terminal process tree (PID {detail}) |
| `errors.processTreeStopFailed` | 无法终止终端进程树：{detail} | Could not stop terminal process tree: {detail} |
| `errors.projectFolderInvalid` | 项目目录不存在，请先检查项目配置。 | Project folder not found. Check the project settings. |
| `errors.projectNameEmpty` | 项目名称不能为空 | Project name cannot be empty |
| `errors.projectNameLength` | 项目名称需为 2–16 个字符 | Project name must be 2–16 characters |
| `errors.projectNotFound` | 项目不存在 | Project not found |
| `errors.projectPathMissing` | 所选项目目录不存在 | The selected project folder does not exist |
| `errors.projectRunning` | 项目仍有运行中的命令，请先停止后再删除 | This project has running commands. Stop them before deleting it. |
| `errors.selectBranch` | 请选择一个分支 | Choose a branch |
| `errors.sessionNotFound` | 找不到该会话 | Session not found |
| `errors.sessionUnavailable` | 会话状态不可用 | Session state unavailable |
| `errors.stopBeforePathChange` | 请先停止该项目中的运行命令，再修改项目目录 | Stop this project's running commands before changing its folder |
| `errors.stopBeforeSwitch` | 请先停止此项目中的运行命令，再切换分支。 | Stop this project's running commands before switching branches. |
| `errors.terminalClosed` | 终端已关闭，请重新启动 | Terminal is closed. Restart it to continue. |
| `errors.terminalConnectFailed` | 连接终端失败：{detail} | Could not connect terminal: {detail} |
| `errors.terminalCreateFailed` | 创建终端失败：{detail} | Could not create terminal: {detail} |
| `errors.terminalInputFailed` | 发送终端输入失败：{detail} | Could not send terminal input: {detail} |
| `errors.terminalReadFailed` | 读取终端失败：{detail} | Could not read terminal: {detail} |
| `errors.terminalResizeFailed` | 调整终端尺寸失败：{detail} | Could not resize terminal: {detail} |
| `errors.terminalSessionClosed` | 终端会话已关闭 | Terminal session is closed |
| `errors.terminalStartFailed` | 启动终端失败：{detail} | Could not start terminal: {detail} |
| `errors.vscodeMissing` | 未检测到 VS Code，请重新扫描。 | VS Code was not detected. Scan again. |
| `errors.vscodeOpenFailed` | 无法打开 VS Code：{detail} | Could not open VS Code: {detail} |
| `errors.windowsAppsUnreadable` | 无法读取 Windows 已安装应用列表 | Could not read the list of installed Windows apps |
| `errors.workingDirectoryMissing` | 工作目录不存在：{detail} | Working directory not found: {detail} |
| `palette.amber` | 琥珀黄 | Amber |
| `palette.blue` | 蓝色 | Blue |
| `palette.common` | 常用 | Standard |
| `palette.cyan` | 青色 | Cyan |
| `palette.dopamine` | 多巴胺 | Dopamine |
| `palette.green` | 绿色 | Green |
| `palette.neonBlue` | 荧光蓝 | Neon blue |
| `palette.neonCyan` | 荧光青 | Neon cyan |
| `palette.neonGreen` | 荧光绿 | Neon green |
| `palette.neonLime` | 荧光黄绿 | Neon lime |
| `palette.neonOrange` | 荧光橙 | Neon orange |
| `palette.neonOrangeRed` | 荧光橙红 | Neon orange-red |
| `palette.neonPurple` | 荧光紫 | Neon purple |
| `palette.neonRed` | 荧光红 | Neon red |
| `palette.neonTeal` | 荧光青蓝 | Neon teal |
| `palette.neonYellow` | 荧光黄 | Neon yellow |
| `palette.orange` | 橙色 | Orange |
| `palette.purple` | 紫色 | Purple |
| `palette.red` | 赤红 | Crimson |
| `palette.teal` | 青蓝 | Teal |
| `palette.vermilion` | 朱红 | Vermilion |
| `palette.yellowGreen` | 黄绿 | Yellow-green |
| `projectEditor.addTitle` | 添加项目 | Add project |
| `projectEditor.chooseColor` | 选择{name} | Choose {name} |
| `projectEditor.chooseDirectory` | 选择目录 | Choose folder |
| `projectEditor.chooseDirectoryTitle` | 选择项目目录 | Choose project folder |
| `projectEditor.chooseImage` | 选择图片 | Choose image |
| `projectEditor.editTitle` | 编辑项目 | Edit project |
| `projectEditor.enterName` | 请输入项目名称 | Enter a project name |
| `projectEditor.eyebrow` | 项目 | PROJECT |
| `projectEditor.image` | 项目图片 | Project image |
| `projectEditor.imageHint` | 可选，PNG / JPG / WebP，最大 2 MB | Optional, PNG / JPG / WebP, up to 2 MB |
| `projectEditor.imagePreview` | 项目图片预览 | Project image preview |
| `projectEditor.imageReadFailed` | 图片读取失败，请重新选择 | Could not read the image. Please choose it again. |
| `projectEditor.imageTooLarge` | 图片不能超过 2 MB | Image must be 2 MB or smaller |
| `projectEditor.initials` | 侧栏名称 | Sidebar label |
| `projectEditor.initialsHint` | 可选，2–12 个字符；空格分隔 | Optional, 2–12 characters; use spaces to split lines |
| `projectEditor.initialsLength` | 侧栏名称需为 2–12 个字符 | Sidebar label must be 2–12 characters |
| `projectEditor.initialsPlaceholder` | 例如 CO 多签 | e.g. CO Multi-sign |
| `projectEditor.name` | 项目名称 | Project name |
| `projectEditor.nameHint` | 2–16 个字符 | 2–16 characters |
| `projectEditor.nameLength` | 项目名称需为 2–16 个字符 | Project name must be 2–16 characters |
| `projectEditor.namePlaceholder` | 例如 Nimbo | e.g. Nimbo |
| `projectEditor.paletteLabel` | 选择主题色分类 | Choose a color palette |
| `projectEditor.path` | 项目目录 | Project folder |
| `projectEditor.pathPlaceholder` | 选择一个本地项目文件夹 | Choose a local project folder |
| `projectEditor.preview` | 项目图标预览 | Project icon preview |
| `projectEditor.random` | 随机 RGB | Random RGB |
| `projectEditor.randomTitle` | 从 RGB 色域生成新配色 | Generate a color from the RGB color space |
| `projectEditor.removeImage` | 移除图片 | Remove image |
| `projectEditor.save` | 保存项目 | Save project |
| `projectEditor.selectImageType` | 请选择 PNG、JPG 或 WebP 图片 | Choose a PNG, JPG, or WebP image |
| `projectEditor.selectPath` | 请选择项目目录 | Choose a project folder |
| `projectEditor.themeColor` | 主题色 | Theme color |
| `resource.cpuTitle` | 合计 CPU：{value}，Nimbo 主进程：{main} | Total CPU: {value}, Nimbo main process: {main} |
| `resource.label` | Nimbo 及子进程资源用量 | Nimbo and child process resource usage |
| `resource.memoryTitle` | 合计内存：{value}，Nimbo 主进程：{main} | Total memory: {value}, Nimbo main process: {main} |
| `settings.closeToTray` | 关闭时最小化到托盘 | Minimize to tray on close |
| `settings.closeToTrayHint` | 后台命令保持运行，可从系统托盘重新打开窗口。 | Commands keep running in the background. Reopen the window from the system tray. |
| `settings.enUS` | English | English |
| `settings.eyebrow` | 偏好设置 | PREFERENCES |
| `settings.language` | 界面语言 | Display language |
| `settings.languageHint` | 选择应用界面使用的语言。 | Choose the language used throughout the app. |
| `settings.openConfig` | 打开本地配置文件 | Open local settings file |
| `settings.saveLanguageFailed` | 保存语言设置失败，已恢复原语言。 | Could not save the language setting. The previous language has been restored. |
| `settings.title` | 设置 | Settings |
| `settings.zhCN` | 简体中文 | 简体中文 |
| `tabs.addCommand` | 添加命令 | Add command |
| `tabs.deleteCommand` | 删除命令 {name} | Delete command {name} |
| `tabs.deleteNamed` | 删除 {name} | Delete {name} |
| `tabs.editCommand` | 编辑命令 | Edit command |
| `tabs.projectCommands` | 项目命令 | Project commands |
| `toolbar.clear` | 清空日志 | Clear output |
| `toolbar.exited` | 已退出 | Exited |
| `toolbar.failed` | 失败 | Failed |
| `toolbar.ready` | 就绪 | Ready |
| `toolbar.reload` | 重新启动 | Restart |
| `toolbar.running` | 运行中 | Running |
| `toolbar.start` | 启动 | Start |
| `toolbar.starting` | 正在启动 | Starting |
| `toolbar.stop` | 停止 | Stop |
| `toolbar.stopped` | 已停止 | Stopped |
| `toolbar.stopping` | 正在停止 | Stopping |
| `welcome.addFirst` | 添加第一个项目 | Add your first project |
| `welcome.copy` | 把常用项目和启动命令放在一起。服务在后台持续运行，切换项目也会保留各自的日志。 | Keep your projects and launch commands together. Services keep running in the background, and each project retains its own logs. |
| `welcome.eyebrow` | 本地工作区 | LOCAL WORKSPACE |
| `welcome.footer` | Windows 优先 · 本地运行 | Windows first · Runs locally |
| `welcome.title` | 开发环境，整齐一点。 | A tidier development setup. |
| `welcome.workspace` | 项目工作区 | Project workspace |
| `window.close` | 关闭 | Close |
| `window.closeToTray` | 关闭到托盘 | Close to tray |
| `window.maximizeOrRestore` | 最大化或还原 | Maximize or restore |
| `window.maximizeRestore` | 最大化 / 还原 | Maximize / Restore |
| `window.minimize` | 最小化 | Minimize |

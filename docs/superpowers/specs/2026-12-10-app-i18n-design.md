# Nimbo 应用中英文国际化设计

## 目标

消除 Nimbo 固定界面文案中英文混用的问题，并提供完整的英文和简体中文界面。默认使用简体中文，用户可以在系统设置中切换语言；选择立即生效并保存到现有本地配置文件。

## 语言资源与配置

- 使用 Vue 3 Composition API 兼容的 `vue-i18n`，配置 `legacy: false`。
- 将固定文案集中管理在 `src/locales/zh-CN.json` 和 `src/locales/en-US.json`，通过 `src/i18n.ts` 创建全局实例。
- 为设置结构增加 `locale` 字段；Rust 反序列化缺少该字段时默认 `zh-CN`，保证旧配置文件可继续读取。
- 系统设置增加语言选择项，显示“简体中文 / English”；变更后即时切换界面，并通过 Tauri 设置命令写回本地 `settings.json`。
- 英文资源作为 fallback，避免缺失翻译时界面显示原始 key。

## 文案覆盖范围

所有应用自带的固定界面文案都纳入资源文件，包括：

- 标题栏、空项目引导、侧边栏和右键菜单。
- 命令标签、启动/停止/Reload 操作、运行状态和资源用量标签。
- 分支选择器的标题、提示、加载状态、空状态和错误说明。
- 项目与命令编辑器的标题、字段、占位文字、校验错误和操作按钮。
- 系统设置、关闭行为、语言名称、配置文件入口和应用内提示。
- 按钮的 `title`、`aria-label`、对话框标签和其他辅助说明。

用户输入或项目产生的内容保持原样：项目名称、侧栏文字、命令名称与命令行、文件路径、Git 分支名、终端输出，以及操作系统/Git 返回的原始诊断信息。

## 状态与错误处理

- 启动时从 `settings.json` 加载 `locale`，同步设置 Vue I18n 全局语言。
- 语言保存失败时恢复界面为原语言，并显示当前语言对应的错误提示。
- 配置不存在或 `locale` 值不受支持时使用 `zh-CN`。
- 所有内置文案使用稳定的分组 key（例如 `settings.language`, `projectEditor.title.create`, `commandToolbar.status.running`），不在模板内拼接中英文句子。

## 验收标准

- 新配置和旧配置启动后默认展示简体中文。
- 设置中可在简体中文与 English 间切换，切换立即生效，重启后保持选择。
- 所有应用自带固定文案随语言切换，不再出现标题、弹框或操作栏中英文混搭。
- 项目和终端的用户内容不会被翻译或改写。
- Vue TypeScript/Vite 构建和 Rust 编译通过。

## 参考

- Vue I18n Composition API 使用 `legacy: false`：[官方 Composition API 指南](https://vue-i18n.intlify.dev/guide/advanced/composition)

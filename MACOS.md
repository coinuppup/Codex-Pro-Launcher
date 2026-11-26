# macOS 构建与使用

macOS 版本从本仓库源码构建。它使用本机已安装的官方 ChatGPT/Codex 应用，通过 CDP 注入增强界面，不修改官方应用包。

## 构建

需要 macOS、Rust 1.85+、Node.js 22+，以及 `/Applications/ChatGPT.app`。在仓库根目录运行：

```bash
npm run build:macos
```

产物位于 `private/build/macos/Codex-Pro-Launcher.app`。也可以用 `--app-path /path/to/ChatGPT.app` 指向其他安装位置。首次运行前须**完全退出**已打开的官方 ChatGPT/Codex；然后打开生成的启动器应用。普通官方应用若已在运行且没有 CDP 端口，启动器会明确报错，不会强行关闭它。

## 验证与限制

在不影响当前官方应用的情况下，可用独立配置启动一个测试实例，再执行 `--attach-only --debug-port 端口号` 检查注入。macOS 上可运行 `cargo test --workspace` 和 `npm run check`。Windows 专有的安装与发布流程仍需在 Windows 上执行。

此构建是本机未签名应用，不是正式 macOS 发布包。macOS 版本的第三方同步、外部 Diff 窗口置前与 Windows 专用功能尚未做端到端验证。右侧文件**标签页**拖入聊天沿用项目原有注入模块；右侧文件树条目拖入聊天不属于原项目已确认的功能。

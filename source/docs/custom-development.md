# Agent HUD 定开迭代规范

本仓库从上游 `v0.7.5`（`16e5253210fef0dc17bb45b4e991e9eb926e83fc`）派生。源码远端名为 `upstream`，本地集成分支为 `custom/main`。上游 release 对应本机官方应用 0.7.5（521）。公开源码中各工作区的初始版本为 0.1.0。功能范围以该标签中的源码和实际验证为准。

## 从需求到版本

1. 在 BrainStream 项目的 `requests/` 登记使用场景，在 `tasks/HUD-NNN.md` 写明需求 ID、目标平台和可以实际观察的验收结果。
2. 从 `custom/main` 建立 `feature/HUD-NNN-短名` 或 `fix/HUD-NNN-短名`。仓库维护使用 `chore/HUD-NNN-短名`。每次提交解决一个可审阅的问题，标题采用 `HUD-NNN 动词和对象`。项目初始化使用 HUD-001。
3. 按上游贡献指南开发。客户端专属的路径和解析器放在 `src/crates/agents`，主机发现和系统调用放在 `platform`，会话、去重、计量和 SQLite 状态由 `core` 管理，`runtime` 组合这些层。设置页和悬浮面板分别位于 `src/packages/app`、`src/packages/hud`。新增客户端先核对真实数据格式，再用不含私人内容的样本验证。同一个会话的多份证据只计一次。
4. 在任务卡写明实际执行的命令、结果、对应提交和未覆盖平台。PM 或独立评审者核对差异和验收样例，通过后合并至 `custom/main`。出现回归时，用 `git revert` 撤销已合入的改动，保留提交记录。
5. 本地应用交付在已验收的提交上创建带注释的标签 `custom/v0.7.5.N`（N 从 1 递增）。任务卡记录上游基线、标签、功能范围、构建入口和已知限制。后续升级上游时，先 `git fetch upstream --tags`，在单独的升级分支合并指定的新标签。核对上游新增源码是否归入 `source/`，工作流是否位于仓库根的 `.github/workflows/`，再验证接口、锁文件、本地补丁和回归结果后合回定开主线。

## 开发与核验

Git 仓库根目录是 `Projects/agent-hud/`，包含项目记录和 `source/` 下的应用。运行构建、调试和测试命令前，从仓库根目录执行 `cd source`。使用 Node.js 24+、项目指定的 pnpm 11.22.0、Rust 1.90+ 和本平台 Tauri 依赖。打包还需要 Bun。

| 操作 | 命令或验收方式 |
|---|---|
| 安装工作区依赖 | `pnpm install --frozen-lockfile` |
| 调试浏览器 UI | `pnpm run engine:build` 后执行 `pnpm run dev`，打开本机 1420 端口。与已安装应用并行开发时给开发引擎指定独立的 `AGENTHUD_DATA_DIR`。 |
| 验证代码 | 提交前执行 `pnpm run format` 并复核差异。按 CI 建立 `src/apps/desktop/src-tauri/resources` 目录，再执行 `pnpm run check`、`pnpm run lint`、`pnpm test`。后者包含独立 ACP 工作区与前端测试。 |
| macOS 桌面包 | `pnpm run build:macos -- --bundle`，产物位于 `target/release/bundle/`。桌面交互、浏览器预览和引擎采集分别记录实测结果。 |
| 追溯本地改动 | `git log --oneline v0.7.5..custom/main` 和 `git diff --stat v0.7.5...custom/main` |

代码边界、平台适配、Swift 参考实现的对齐规则和第三方素材声明沿用上游文档。[贡献指南](../CONTRIBUTING.md) · [开发手册](development.md) · [客户端接口约定](agent-contract.md) · [第三方声明](third-party.md)

已有打包记录的工作区要留意 `src/apps/desktop/src-tauri/resources/agent-hud-engine`。Tauri 会把这个资源复制到测试输出目录，可能覆盖同名测试引擎。改过采集逻辑后，先用当前提交重新构建桌面包，再串行执行完整 Rust 回归。HUD-002 的 Qoder 回归曾因测试运行了旧资源而失败。

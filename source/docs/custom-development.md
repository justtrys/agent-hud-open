# Agent HUD 定开迭代规范

本仓库从上游 `v0.7.5`（`16e5253210fef0dc17bb45b4e991e9eb926e83fc`）派生，对应本机官方应用 0.7.5（521）。公开源码中各工作区的初始版本为 0.1.0。`upstream` 用于获取上游更新，`origin` 指向定制仓库。定制版只有一条长期开发主线。[定制主线 `custom/main`](https://github.com/justtrys/agent-hud-open/tree/custom/main)

## 从需求到版本

```mermaid
flowchart LR
  issue["登记 Issue"] --> plan["排入目标版本"]
  plan --> change["提交引用 Issue"]
  change --> accept["验收并进入 custom/main"]
  accept --> closed["关闭 Issue"]
  closed --> release["按里程碑打标签并发布"]
```

### 1. 登记和排期

每个可独立验收的需求或缺陷对应一个 GitHub Issue。先查重，已有条目直接补充。需求写明谁在什么场景需要什么行为，缺陷写明应用版本、平台、复现步骤、实测与预期。两者都列出能判断完成的验收条件。BrainStream 已登记的事项在 `requests/` 和 `tasks/` 中链接该 Issue，状态与验收结果以 Issue 为准。[定制仓库 Issues](https://github.com/justtrys/agent-hud-open/issues)

PM 排期时将 Issue 归入以目标应用版本命名的 Milestone，例如 `0.7.5-custom.3`。待评估事项留在开放列表，确定范围后再排期。流程、文档等维护工作也可按 Issue 交付，仅在影响某个应用版本时纳入对应里程碑。[版本里程碑](https://github.com/justtrys/agent-hud-open/milestones)

### 2. 提交和集成

每个 commit 完成一项可审阅的改动。提交标题采用 `类型(可选范围): 动词和对象 (#Issue编号)`，例如下列示意中的 `#42` 和 `#43`。新增行为用 `feat`，修复缺陷用 `fix`，仅修改文档、测试、重构、CI 或维护配置时可分别用 `docs`、`test`、`refactor`、`ci`、`chore`。[Conventional Commits 1.0.0](https://www.conventionalcommits.org/zh-hans/v1.0.0/)

```text
feat(agents): 读取新客户端的会话记录 (#42)
fix(hud): 修复深色主题下的图标显示 (#43)
```

小改动可在同步后的 `custom/main` 上验证并提交。需要并行开发、隔离或 PR 评审时，从最新 `custom/main` 建立临时分支 `issue/<编号>`，例如 `issue/43`。PR 目标选定制仓库的 `custom/main`，列出关联 Issue、改动和验证结果。合入且确认改动已在主线后清理对应临时分支。出现回归时，在 Issue 中记录影响，必要时用 `git revert` 还原相关提交。

### 3. 验收和关闭

实施者在 Issue 或关联 PR 记录实测平台、对应提交和验证结果。产品改动逐项核对 Issue 的验收条件。PM 或评审者复核重要改动。验收通过且实现已进入 `custom/main` 后关闭 Issue。如果 `custom/main` 已设为 GitHub 默认分支，可在验收通过的 PR 描述中写 `Closes #43`，让合并自动关闭对应 Issue。直接提交或仓库默认分支仍为其他分支时，在 Issue 中链接主线提交并手动关闭。[GitHub 的 Issue 关闭规则](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue)

### 4. 交付版本

一个版本可包含多项已验收的 Issue。发布前核对 Milestone，将未完成的条目移回待排期或排入后续版本。对本次发布的 `custom/main` 提交构建、回归并验收安装包，核对应用版本与构建号。沿用 `0.7.5-custom.N` 的应用版本和 `custom/v0.7.5.N` 的带注释 Git 标签，例如 `0.7.5-custom.3` 对应 `custom/v0.7.5.3`。已交付序号依次递增，每个标签固定指向当次验收的提交。

将当次标签推送到 `origin`，用同一标签发布 GitHub Release。版本说明列出功能、修复及关联 Issue，注明支持平台、安装包或实际交付入口和已知限制。交付后关闭该 Milestone。单独完成文档或仓库维护时，可在主线验收并关闭 Issue，等有应用变更需要交付时再发版。[定制版 Releases](https://github.com/justtrys/agent-hud-open/releases)

## 源码与上游

以下源码路径均相对 `source/`。客户端专属路径和解析器位于 `src/crates/agents`，主机发现和系统调用位于 `platform`，会话、去重、计量和 SQLite 状态由 `core` 管理，`runtime` 组合这些层。设置页与悬浮面板分别位于 `src/packages/app` 和 `src/packages/hud`。新增客户端先核对真实数据格式，再用不含私人内容的样本验证。同一会话的多份证据只计一次。

升级上游时开 Issue 写明目标标签，执行 `git fetch upstream --tags`，再在该 Issue 的临时分支合并指定标签。核对新增源码在 `source/` 下、CI 工作流在仓库根的 `.github/workflows/` 下，验证接口、锁文件和定制功能后合回 `custom/main`。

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

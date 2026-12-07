# Agent HUD 定制版

本项目从 Agent HUD `v0.7.5` 派生，本地集成分支为 `custom/main`。当前应用为 [Agent HUD Custom 0.7.5-custom.2](<releases/0.7.5-custom.2/Agent HUD Custom.app>)。[版本验收](tasks/HUD-003.md)

## 查看 Git 分支和提交

在编辑器或 Git 客户端中打开 **BrainStream/Projects/agent-hud** 这个文件夹。源码在 `source/`，需求在 `requests/`，工作包在 `tasks/`，三者使用同一个项目仓库。

以下命令从 BrainStream 工作目录执行。

```sh
cd Projects/agent-hud
git status --short --branch
git branch -v
git log --graph --oneline --decorate v0.7.5..custom/main
git tag --list 'custom/v*'
```

| 已交付版本 | 开发分支 | 版本标签和提交 |
|---|---|---|
| 三款本机客户端集成 | `feature/HUD-002-local-agents` | `custom/v0.7.5.1` · `90ea34ef` |
| DeepWorks 官方图标 | `fix/HUD-003-deepworks-icon` | `custom/v0.7.5.2` · `38805712` |

## 项目资料

| 入口 | 用途 |
|---|---|
| [项目档案](project.md) | 项目范围、负责人及上游来源 |
| [REQ-008 项目初始化](requests/REQ-008/README.md) | 用户原始要求和验收方法 |
| [HUD-001 工作包](tasks/HUD-001.md) | 建仓基线和规范验收证据 |
| [源码与迭代规范](source/docs/custom-development.md) | Git 分支、版本、主要模块与验证命令 |
| [REQ-009 本机 Agent 集成](requests/REQ-009/README.md) | 本轮场景、交付版本和验收结果 |
| [客户端使用说明](source/docs/local-agents.zh-CN.md) | 如何在设置、会话和用量页查看三款客户端 |
| [REQ-010 DeepWorks 官方图标](requests/REQ-010/README.md) | 图标修复和验收结果 |
| [REQ-011 项目目录纳入 Git](requests/REQ-011/README.md) | 仓库位置、历史提交与版本标签的核验 |

## 本机构建

从项目根目录进入 `source/` 运行构建、签名与核验。本机已经准备好 Rust、pnpm 和 Bun。新检出的副本按[源码构建说明](source/docs/build-from-source.zh-CN.md)准备工具。

```sh
cd source
source ../.build-tools/env.sh
pnpm install --frozen-lockfile
pnpm --filter @agent-hud/desktop exec tauri build --bundles app
codesign --force --sign - "target/release/bundle/macos/Agent HUD Custom.app"
codesign --verify --deep --strict "target/release/bundle/macos/Agent HUD Custom.app"
```

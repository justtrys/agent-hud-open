# Agent HUD 定制版

本项目从 Agent HUD `v0.7.5` 派生，定制开发统一进入 [`custom/main`](https://github.com/justtrys/agent-hud-open/tree/custom/main)。当前应用版本为 `0.7.5-custom.2`。本机安装包存放在 `releases/0.7.5-custom.2/Agent HUD Custom.app`。

## 提需求、报缺陷、查版本

1. 每个独立需求或缺陷开一个 Issue，写清预期结果和验收方法。遇到缺陷时一并提供应用版本和复现步骤。[提交 Issue](https://github.com/justtrys/agent-hud-open/issues/new/choose)
2. 用 Issue 编号串起讨论、提交和验收。开发者在提交标题中用 `feat`、`fix` 等类型说明改动，需要隔离或评审时使用临时分支。[开发与发布规范](source/docs/custom-development.md)
3. 在 Milestone 查看某个应用版本计划纳入的 Issue，交付内容按标签和版本说明查阅。[版本计划](https://github.com/justtrys/agent-hud-open/milestones) · [GitHub Releases](https://github.com/justtrys/agent-hud-open/releases)

## 已交付版本

| 应用版本 | 用户可见的变化 | 签收标签与提交 |
|---|---|---|
| `0.7.5-custom.2` | [DeepWorks 显示官方图标](tasks/HUD-003.md) | [custom/v0.7.5.2](https://github.com/justtrys/agent-hud-open/tree/custom/v0.7.5.2) · `38805712` |
| `0.7.5-custom.1` | [集成 WorkBuddy AI、Qoder 和 DeepWorks](tasks/HUD-002.md) | [custom/v0.7.5.1](https://github.com/justtrys/agent-hud-open/tree/custom/v0.7.5.1) · `90ea34ef` |

## 本地仓库

从 BrainStream 工作目录执行以下命令。仓库根目录包含应用源码 `source/`、需求记录 `requests/` 和工作包 `tasks/`。

```sh
cd Projects/agent-hud
git status --short --branch
git log --graph --oneline --decorate v0.7.5..custom/main
git tag --list 'custom/v*'
```

## 项目资料

| 入口 | 用途 |
|---|---|
| [项目档案](project.md) | 项目范围、负责人及上游来源 |
| [REQ-008 项目初始化](requests/REQ-008/README.md) | 用户原始要求和验收方法 |
| [HUD-001 工作包](tasks/HUD-001.md) | 建仓基线和规范验收证据 |
| [源码与迭代规范](source/docs/custom-development.md) | Issue、提交、验收和发版流程，以及主要模块与验证命令 |
| [REQ-009 本机 Agent 集成](requests/REQ-009/README.md) | 本轮场景、交付版本和验收结果 |
| [客户端使用说明](source/docs/local-agents.zh-CN.md) | 如何在设置、会话和用量页查看三款客户端 |
| [REQ-010 DeepWorks 官方图标](requests/REQ-010/README.md) | 图标修复和验收结果 |
| [REQ-011 项目目录纳入 Git](requests/REQ-011/README.md) | 仓库位置、历史提交与版本标签的核验 |
| [REQ-012 开发流程调整](requests/REQ-012/README.md) | Issue、提交和版本迭代规范的验收记录 |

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

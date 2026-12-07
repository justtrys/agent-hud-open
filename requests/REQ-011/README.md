# REQ-011 在 Agent HUD 项目目录查看 Git 历史

用户在项目目录没有看到分支和提交，确认要用 `Projects/agent-hud` 作为 Git 根目录，将源码与项目记录一起纳入版本管理。

已从项目根验证 `git branch -v`、`git log` 和 `git tag --list 'custom/v*'` 可显示此前的开发分支、合并提交及两个定制版标签。从 `source/` 运行应用构建。常用命令见[项目首页](../../README.md)，验收记录见 [HUD-004](../../tasks/HUD-004.md)。

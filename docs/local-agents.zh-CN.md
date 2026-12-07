# 在 macOS 查看 WorkBuddy AI、Qoder 和 DeepWorks

这次定制基于 Agent HUD v0.7.5。以下路径和记录格式已经对照 WorkBuddy AI 海外版 5.11.4、Qoder 海外版 0.6.1 和 DeepWorks 1.5.5 核对。

## 在哪里看

1. 在定制版打开 **设置 → 智能体**。三款客户端在列表中的名称依次是 **WorkBuddy**、**Qoder** 和 **DeepWorks**。确认要查看的来源已启用。
2. 从菜单栏打开 **统计… → 会话**，在 **全部来源** 中选相应客户端，点开一条会话查看详情。刚安装的客户端要先产生本地会话记录，才会有历史可看。
3. 在同一窗口切到 **用量**，选择涵盖该次会话的日期范围，按智能体查看 Token。积分、上下文占用率和累计 Token 的含义不同，下表列出各项的依据。

| HUD 中的来源 | 会话与计量依据 | 如何理解结果 |
|---|---|---|
| **WorkBuddy**（含 WorkBuddy AI 海外版） | 海外版从 `~/.workbuddy-ai/projects/` 的 JSONL 读取会话、模型、Token 和子会话，从同一安装目录的 `workbuddy.db` 补充标题、上下文用量及已有积分。常规版使用 `~/.workbuddy/`。 | 两个版本共用 WorkBuddy 这一来源。并存时，每条会话只关联自己安装目录的数据库。缓存读取计入输入明细，推理计入输出明细，各分项只计一次。有上下文用量与上限就能显示占用率，即使该会话没有积分记录。 |
| **Qoder**（海外版） | 优先读取 `~/.qoder/projects/` 下的会话 JSONL。缺少对应会话文件时，从 `~/.qoder/logs/sessions/` 下的运行分段读取轮次、状态、用户提示预览，以及客户端写入的 Token。自定义 `QODER_CONFIG_DIR` 时，两个路径跟随该目录。 | 同一会话只显示一次。完整记录可提供对话正文，仅有运行分段时只能看到提示预览。某些付费轮次仅按积分结算，HUD 按客户端报告的 Token 显示，可能为 0。 |
| **DeepWorks** | 从 `~/Library/Application Support/com.deepexi.deepworks/deepworks-engine-data/xdg/data/opencode/opencode.db` 只读获取带助手记录的会话、标题、工作目录、父子关系、模型和 Token。 | 受管数据库单独归入 DeepWorks，独立 OpenCode 的会话归入 OpenCode。统计使用助手记录里的输入、输出、推理、缓存读取和缓存写入。此接入提供历史与计量，范围限于本机数据库。 |

这次定制核对的是 macOS 本地发现、会话和计量。WorkBuddy AI 海外版与 Qoder 海外版的在线账户额度、发送消息和交互控制需要各自的渠道，其中 Qoder 的会话来源与事件优先级沿用上游。DeepWorks 目前只读，不提供额度查询、实时运行状态或消息控制。

## 定制版与官方版并用

启动 **Agent HUD Custom.app**，定制版的本地索引和设置默认保存在 `~/Library/Application Support/local.brainstream.agenthud.custom/`。它从客户端记录建立自己的索引，首次打开时可等收集完成再看历史统计。官方发行版提供的 Agent HUD Remote 属于上游产品扩展，仍可在官方应用中使用。[上游平台说明](platforms.md)

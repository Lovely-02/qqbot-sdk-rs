# 从 0.6.2 迁移

本页适用于 0.6.2 之后的开发版。升级 Rust、Node.js 或 Python SDK 时，可以先搜索左栏中的旧名称，再按右栏修改。平台变更见 [QQ 机器人变更记录](https://bot.q.qq.com/wiki/develop/api-v2/changelog.html)。

## 事件和公告

| 原有调用 | 迁移方式 |
| --- | --- |
| `GROUP_MSG_RECEIVE`、`GROUP_MSG_REJECT`、`GroupMessageSetting` | 订阅 [`GROUP_BOT_RECV_SCOPE_CHANGE`](/events/group#机器人状态与权限)，主题为 `notice.group.bot.scope`，模型为 `GroupBotRecvScopeChange`。比较 `previous_recv_msg_setting` 和 `recv_msg_setting` |
| `guilds` 或 `channels` 的 `create_announcement`、`delete_announcement`，Node.js 的 `createAnnouncement`、`deleteAnnouncement` | [频道公告已下线](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/channel/content/announces/post_channel_announces.html)。需要置顶现有消息时使用 [`pin_message` 与 `unpin_message`](/api/channels#精华与撤回)，Node.js 使用 `pinMessage` 与 `unpinMessage`。[群公告查询](/api/groups#群公告与入群须知)仍可用 |
| [频道消息及频道私信](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/template/model.html)的 `seq` | 排序改读 `seq_in_channel`。网关恢复连接使用的序号和被动回复的 `msg_seq` 保持原用法 |

## 消息与按钮

| 原有调用 | 迁移方式 |
| --- | --- |
| 单聊和群聊 Markdown 的 `template_id`、`custom_template_id` | 用 [`markdown(content)`](/guide/message-controls) 或 `markdown.content` 发送正文。子频道和频道私信可继续使用 [`markdown_template`](/guide/message-controls#频道模板) 或 `markdown_value`。键盘模板和订阅消息模板仍可用 |
| [按钮](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/trans/msg-btn.html)的 `action.click_limit` 和 `action.at_bot_show_channel_list` | 删除这两个字段。即使值为 `0` 或 `false`，携带字段也会被拒绝 |
| [旧提及格式](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/trans/text-chain.html) | [`at(user_id)` 和 `at_all()`](/guide/message-format) 继续可用，SDK 自动生成新版标签。`at("all")` 仍表示提及全体。群聊提及个人时在 Markdown 正文中写入 `<qqbot-at-user id="成员的 member_openid" />` |
| 单聊或群聊发送 Ark | 改用[图文卡片](/guide/message-controls#ark、embed-与图文卡片)等支持的类型。仍可接收 Ark，频道保留发送能力 |
| Rust 完整列举 `MessageRequest` 或 `StreamMessageRequest` 字段 | 补上 `suggest_prompt: None` 或使用 `..Default::default()`。参见[单聊自动建议](/guide/message-controls#单聊自动建议)和[流式输出](/api/users#让回答逐段出现) |

`segment.raw` 也会检查上表中已废弃的 Markdown 模板字段和按钮字段。使用它回复时，须在请求体中自行填写回复标识。

## 检查请求参数

- **被动回复**　[回复方法](/api/messages)要求一个非空的 `msg_id` 或 `event_id`。消息用 `d.id`，支持被动回复的通知和互动使用外层 `id`。[确认互动](/api/interactions#respond)单独使用 `d.id`。
- **成员分页**　[`role_members_page`](/api/guilds#role-members-page)（Node.js 为 `roleMembersPage`）的 `start_index` 改为字符串，直接传入上一页的 `next`。查[入群申请、黑名单和审批策略](/api/groups#选择分页方式)时，代理需要保留 GET 请求体。
- **富媒体**　单聊和群聊发送时只引用 `media.file_info`。分片合并或二进制直传时，请提供 [`file_name`](/api/messages#上传富媒体)。
- **请求重试**　如果应用自己处理重试，请先检查 [SDK 的凭证刷新和退避规则](/guide/operations#凭证刷新与重试)，避免重复发送。

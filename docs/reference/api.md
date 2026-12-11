# 🗂️ 三端 HTTP API 对照

HTTP 调用只需已创建的 Bot，可以与 WebSocket、Webhook 一起使用。下表示例中的 `bot` 来自各平台的快速上手。

## 按接口分组查阅

每个分组有三端调用示例、常用场景与逐方法参数。下方仍提供方法名总表。Rust 的三个网关查询在 Bot 上直接调用，Node.js 和 Python 可通过 `api.bot` 调用。

| 专题 | API 分组 |
| --- | --- |
| [机器人资料与网关](../api/bot) | `bot` |
| [好友资料与流式消息](../api/users) | `users` |
| [群聊与成员管理](../api/groups) | `groups` |
| [频道、角色与成员](../api/guilds) | `guilds` |
| [子频道内容与权限](../api/channels) | `channels` |
| [消息发送、撤回与上传](../api/messages) | `messages` |
| [按钮与指令互动接口](../api/interactions) | `interactions` |
| [Markdown 图片素材](../api/materials) | `materials` |
| [机器人菜单](../api/menu) | `menu` |
| [指令面板与目标](../api/panels) | `panels` |
| [运营链接工具](../api/utility) | `utility` |
| [访问凭证与缓存](../api/auth) | `auth` |

## 第一个请求

::: code-group

~~~rust [Rust]
let me = bot.api().bot().me().await?;
println!("{me:?}");
~~~

~~~js [Node.js]
const me = await bot.api.bot.me();
console.log(me);
~~~

~~~python [Python]
me = await bot.api.bot.me()
print(me)
~~~

:::

一般入口为 Rust 的 `bot.api().<分组>().<方法>()`、Node.js 与 Python 的 `bot.api.<分组>.<方法>()`。好友和群聊的 OpenID、频道 ID、子频道 ID、频道私信会话 ID 来自各自场景。在 JS/Python 请求字典里沿用 QQ 官方字段名。

## 素材图片与图文卡片

图片素材通过申请、对象存储直传和完成确认获得 `image_id`、`url`、`preview_url`、`ttl`。用于管理素材时，使用 `materials.list` / `materials.delete`。用于单聊、群聊的普通附件时，查看各端的富媒体指南，发送用的是富媒体会话接口。

::: code-group

~~~rust [Rust]
let data = std::fs::read("hello.png")?;
let image = bot.api().materials().upload("hello.png", "image/png", &data).await?;
println!("{}", image.url);
~~~

~~~js [Node.js]
import { readFile } from 'node:fs/promises';

const data = await readFile('hello.png');
const image = await bot.api.materials.uploadBytes('hello.png', 'image/png', data);
console.log(image.url);
~~~

~~~python [Python]
from pathlib import Path

data = Path("hello.png").read_bytes()
image = await bot.api.materials.upload_bytes("hello.png", "image/png", data)
print(image["url"])
~~~

:::

图文卡片可用 Rust / Node.js 的 `MessageCard::tuwen` / `MessageCard.tuwen`，或 Python 的 `MessageCard.tuwen`。内容字段为 `title`、`description`、`url`、`pic_url`。标题 1–50 字符、描述 1–200 字符，两个链接都使用有效 HTTPS URL。卡片可包装成 `segment::card(card)` / `segment.card(card)` 发送，具体能力取决于应用权限。

## 公共方法索引

按分组列出三端公共方法名。请求和返回类型见 [Rust API 文档](https://docs.rs/qqbot-sdk-rs/0.6.0/qqbot_sdk_rs/)、[Node.js BotApi 声明](https://github.com/Lovely-02/qqbot-sdk-rs/blob/qqbot-sdk-rs-v0.6.0/packages/npm/src/api.ts) 和 [Python API 定义](https://github.com/Lovely-02/qqbot-sdk-rs/blob/qqbot-sdk-rs-v0.6.0/packages/python/python/qqbot_sdk_python/api.py)。平台接口字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

### 机器人 · `bot`

Rust 入口为 `bot.api().bot()`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `me` | `me` | `me` |
| `guilds` | `guilds` | `guilds` |
| `create_dm` | `createDm` | `create_dm` |
| `gateway_url` | `gatewayUrl` | `gateway_url` |
| `gateway_url_bot` | `gatewayUrlBot` | `gateway_url_bot` |
| `gateway_bot` | `gatewayBot` | `gateway_bot` |

### 子频道 · `channels`

Rust 入口为 `bot.api().channels()`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `get` | `get` | `get` |
| `list` | `list` | `list` |
| `update` | `update` | `update` |
| `delete` | `delete` | `delete` |
| `create_announcement` | `createAnnouncement` | `create_announcement` |
| `delete_announcement` | `deleteAnnouncement` | `delete_announcement` |
| `audio_control` | `audioControl` | `audio_control` |
| `enable_mic` | `enableMic` | `enable_mic` |
| `disable_mic` | `disableMic` | `disable_mic` |
| `list_threads` | `listThreads` | `list_threads` |
| `get_thread` | `getThread` | `get_thread` |
| `create_thread` | `createThread` | `create_thread` |
| `delete_thread` | `deleteThread` | `delete_thread` |
| `list_pins` | `listPins` | `list_pins` |
| `pin_message` | `pinMessage` | `pin_message` |
| `unpin_message` | `unpinMessage` | `unpin_message` |
| `create_schedule` | `createSchedule` | `create_schedule` |
| `list_schedules` | `listSchedules` | `list_schedules` |
| `list_schedules_since` | `listSchedulesSince` | `list_schedules_since` |
| `get_schedule` | `getSchedule` | `get_schedule` |
| `update_schedule` | `updateSchedule` | `update_schedule` |
| `delete_schedule` | `deleteSchedule` | `delete_schedule` |
| `add_reaction` | `addReaction` | `add_reaction` |
| `remove_reaction` | `removeReaction` | `remove_reaction` |
| `list_reactions` | `listReactions` | `list_reactions` |
| `recall_message` | `recallMessage` | `recall_message` |
| `message_setting` | `messageSetting` | `message_setting` |
| `online_numbers` | `onlineNumbers` | `online_numbers` |
| `member_permissions` | `memberPermissions` | `member_permissions` |
| `role_permissions` | `rolePermissions` | `role_permissions` |
| `update_member_permissions` | `updateMemberPermissions` | `update_member_permissions` |
| `update_role_permissions` | `updateRolePermissions` | `update_role_permissions` |

### 群聊管理 · `groups`

Rust 入口为 `bot.api().groups()`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `get` | `get` | `get` |
| `bot_state` | `botState` | `bot_state` |
| `upload_file` | `uploadFile` | `upload_file` |
| `members` | `members` | `members` |
| `members_page` | `membersPage` | `members_page` |
| `members_request` | `membersRequest` | `members_request` |
| `join_request_list_request` | `joinRequestListRequest` | `join_request_list_request` |
| `member_blacklist_request` | `memberBlacklistRequest` | `member_blacklist_request` |
| `list_join_approval_strategies_request` | `listJoinApprovalStrategiesRequest` | `list_join_approval_strategies_request` |
| `member` | `member` | `member` |
| `join_request_list` | `joinRequestList` | `join_request_list` |
| `restrict_chat_setting` | `restrictChatSetting` | `restrict_chat_setting` |
| `update_restrict_chat_setting` | `updateRestrictChatSetting` | `update_restrict_chat_setting` |
| `join_request_list_page` | `joinRequestListPage` | `join_request_list_page` |
| `batch_remove_members` | `batchRemoveMembers` | `batch_remove_members` |
| `approve_join_request` | `approveJoinRequest` | `approve_join_request` |
| `member_blacklist` | `memberBlacklist` | `member_blacklist` |
| `member_blacklist_page` | `memberBlacklistPage` | `member_blacklist_page` |
| `update_member_blacklist` | `updateMemberBlacklist` | `update_member_blacklist` |
| `create_join_approval_strategy` | `createJoinApprovalStrategy` | `create_join_approval_strategy` |
| `list_join_approval_strategies` | `listJoinApprovalStrategies` | `list_join_approval_strategies` |
| `list_join_approval_strategies_page` | `listJoinApprovalStrategiesPage` | `list_join_approval_strategies_page` |
| `update_join_approval_strategy` | `updateJoinApprovalStrategy` | `update_join_approval_strategy` |
| `delete_join_approval_strategy` | `deleteJoinApprovalStrategy` | `delete_join_approval_strategy` |
| `execute_join_approval_strategy` | `executeJoinApprovalStrategy` | `execute_join_approval_strategy` |
| `whitelist_join_approval_strategy` | `whitelistJoinApprovalStrategy` | `whitelist_join_approval_strategy` |
| `upload_prepare` | `uploadPrepare` | `upload_prepare` |
| `upload_part_finish` | `uploadPartFinish` | `upload_part_finish` |

### 频道管理 · `guilds`

Rust 入口为 `bot.api().guilds()`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `get` | `get` | `get` |
| `channels` | `channels` | `channels` |
| `create_channel` | `createChannel` | `create_channel` |
| `create_announcement` | `createAnnouncement` | `create_announcement` |
| `delete_announcement` | `deleteAnnouncement` | `delete_announcement` |
| `api_permissions` | `apiPermissions` | `api_permissions` |
| `request_api_permission` | `requestApiPermission` | `request_api_permission` |
| `roles` | `roles` | `roles` |
| `create_role` | `createRole` | `create_role` |
| `update_role` | `updateRole` | `update_role` |
| `delete_role` | `deleteRole` | `delete_role` |
| `add_member_role` | `addMemberRole` | `add_member_role` |
| `remove_member_role` | `removeMemberRole` | `remove_member_role` |
| `remove_member_role_with_body` | `removeMemberRoleWithBody` | `remove_member_role_with_body` |
| `members` | `members` | `members` |
| `members_page` | `membersPage` | `members_page` |
| `member` | `member` | `member` |
| `remove_member` | `removeMember` | `remove_member` |
| `remove_member_with_options` | `removeMemberWithOptions` | `remove_member_with_options` |
| `role_members` | `roleMembers` | `role_members` |
| `role_members_page` | `roleMembersPage` | `role_members_page` |
| `mute_member` | `muteMember` | `mute_member` |
| `mute_guild` | `muteGuild` | `mute_guild` |
| `mute_members` | `muteMembers` | `mute_members` |

### 互动 · `interactions`

Rust 入口为 `bot.api().interactions()`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `respond` | `respond` | `respond` |

### 素材库 · `materials`

Rust 入口为 `bot.api().materials()`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `prepare` | `prepare` | `prepare` |
| `complete` | `complete` | `complete` |
| `list` | `list` | `list` |
| `delete` | `delete` | `delete` |
| `upload` | `upload` | `upload` |
| `upload_bytes` | `uploadBytes` | `upload_bytes` |

### 菜单 · `menu`

Rust 入口为 `bot.api().menu()`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `get` | `get` | `get` |
| `put` | `put` | `put` |

### 消息与媒体 · `messages`

Rust 入口为 `bot.api().messages()`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `upload_media_with` | `uploadMediaWith` | `upload_media_with` |
| `upload_media` | `uploadMedia` | `upload_media` |
| `upload_media_bytes` | `uploadMediaBytes` | `upload_media_bytes` |
| `upload_media_url` | `uploadMediaUrl` | `upload_media_url` |
| `upload_media_request` | `uploadMediaRequest` | `upload_media_request` |
| `send_media` | `sendMedia` | `send_media` |
| `send_media_bytes` | `sendMediaBytes` | `send_media_bytes` |
| `send_media_url` | `sendMediaUrl` | `send_media_url` |
| `send_c2c` | `sendC2c` | `send_c2c` |
| `reply_c2c` | `replyC2c` | `reply_c2c` |
| `send_group` | `sendGroup` | `send_group` |
| `reply_group` | `replyGroup` | `reply_group` |
| `send_channel` | `sendChannel` | `send_channel` |
| `reply_channel` | `replyChannel` | `reply_channel` |
| `send_dm` | `sendDm` | `send_dm` |
| `reply_dm` | `replyDm` | `reply_dm` |
| `delete_channel` | `deleteChannel` | `delete_channel` |
| `delete_c2c` | `deleteC2c` | `delete_c2c` |
| `delete_group` | `deleteGroup` | `delete_group` |
| `delete_dm` | `deleteDm` | `delete_dm` |

### 指令面板 · `panels`

Rust 入口为 `bot.api().panels()`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `list_with_options` | `listWithOptions` | `list_with_options` |
| `list` | `list` | `list` |
| `create` | `create` | `create` |
| `get` | `get` | `get` |
| `update` | `update` | `update` |
| `delete` | `delete` | `delete` |
| `update_target` | `updateTarget` | `update_target` |

### 好友与单聊 · `users`

Rust 入口为 `bot.api().users()`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `get` | `get` | `get` |
| `send_stream` | `sendStream` | `send_stream` |
| `me` | `me` | `me` |
| `guilds` | `guilds` | `guilds` |
| `upload_file` | `uploadFile` | `upload_file` |
| `upload_prepare` | `uploadPrepare` | `upload_prepare` |
| `upload_part_finish` | `uploadPartFinish` | `upload_part_finish` |
| `send_stream_message` | `sendStreamMessage` | `send_stream_message` |

### 工具 · `utility`

Rust 入口为 `bot.api().utility()`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `generate_url_link` | `generateUrlLink` | `generate_url_link` |

### 鉴权 · `auth`

Rust 入口为 `bot.auth()`。Node.js 和 Python 可通过 `bot.auth` 访问。

| Rust | Node.js | Python |
| --- | --- | --- |
| `token` | `token` | `token` |
| `invalidate` | `invalidate` | `invalidate` |
| `app_id` | `appId` | `app_id` |

::: tip 频道撤回提示
`messages.delete_channel` / `messages.deleteChannel` 是默认撤回入口。需要指定是否隐藏提示时，使用 `channels.recall_message` / `channels.recallMessage`。
:::

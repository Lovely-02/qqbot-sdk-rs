# 🗂️ 三端 HTTP API 对照

<script setup>
import ReferenceFilter from '../.vitepress/theme/ReferenceFilter.vue'
</script>

已经创建好 Bot？从[第一个请求](#第一个请求)试试手吧。只调用 HTTP 接口时，无需先启动 WebSocket 或 Webhook。还没安装 SDK 的话，先选一份入门教程。

[🦀 Rust](/rust/) · [🍡 Node.js](/node/) · [🐍 Python](/python/)

## 按接口分组查阅

**12 个分组，141 个方法。** 按任务进入分组，查看三端示例、参数与返回值。知道方法名时，可以直接跳到[公共方法索引](#公共方法索引)。

| 我想做什么 | API 分组 | 常用入口 |
| --- | --- | --- |
| 查询机器人资料或连接网关 | [`bot`](/api/bot) | [当前机器人](/api/bot#me) · [分片配额](/api/bot#gateway-bot) |
| 发消息、回复或撤回 | [`messages`](/api/messages) | [选择会话](/api/messages#按会话选方法) · [上传附件](/api/messages#上传富媒体) |
| 查询好友、逐段输出回答 | [`users`](/api/users) | [好友资料](/api/users#get) · [流式回复](/api/users#send-stream) |
| 管理群聊和入群申请 | [`groups`](/api/groups) | [公告与须知](/api/groups#announcements-page) · [管理权限](/api/groups#bot-state) · [成员分页](/api/groups#members-page) · [入群审批](/api/groups#approve-join-request) |
| 管理频道、角色和成员 | [`guilds`](/api/guilds) | [角色列表](/api/guilds#roles) · [频道成员](/api/guilds#members-page) |
| 管理子频道内容和权限 | [`channels`](/api/channels) | [精华消息](/api/channels#list-pins) · [成员权限](/api/channels#member-permissions) |
| 确认按钮或指令互动 | [`interactions`](/api/interactions) | [确认请求](/api/interactions#respond) · [解析事件](/events/interaction) |
| 管理 Markdown 图片 | [`materials`](/api/materials) | [上传图片](/api/materials#upload) · [素材列表](/api/materials#list) |
| 设置机器人菜单 | [`menu`](/api/menu) | [读取菜单](/api/menu#get) · [替换菜单](/api/menu#put) |
| 配置指令面板 | [`panels`](/api/panels) | [选择场景](/api/panels#选择会话范围) · [投放目标](/api/panels#update-target) |
| 生成机器人分享链接 | [`utility`](/api/utility) | [好友分享链接](/api/utility#generate-url-link) |
| 查看应用 ID 和凭证缓存 | [`auth`](/api/auth) | [应用 ID](/api/auth#app-id) · [缓存刷新](/api/auth#invalidate) |

## 第一个请求

在异步函数中调用 [`me`](/api/bot#me)，试着读出自己的机器人资料。Bot 会自动获取并缓存访问凭证。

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

::: tip 🌸 收到机器人资料啦
下一步可以[监听群聊消息](/events/group)，或用[三端 `/ping` 示例](/guide/projects)验证完整的收发流程。若请求失败，先核对[应用凭据和运行环境](/guide/operations)。
:::

## 素材图片与图文卡片

图片要用在哪里？不同消息形式需要的字段各不相同。

| 用途 | 传入或保存的值 |
| --- | --- |
| [Markdown 图片素材](/api/materials) | 保存 `image_id` 用于管理，`url` 用于内容引用，`preview_url` 仅用于预览。`ttl` 是有效期窗口，单位为秒。 |
| [单聊和群聊附件](/guide/media) | 通过会话接口上传，得到 `file_info`。直接用图片段回复时，SDK 会自动上传。 |
| [图文卡片](/guide/message-controls) | 跳转链接 `url` 和图片链接 `pic_url` 都需要有效的 HTTPS 地址。`qqbot-media://` 只用于素材引用。 |

下面把运行目录中的 `hello.png` 上传到 Markdown 素材库。SDK 自动申请上传任务、向对象存储直传图片并确认完成。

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

组装图文卡片时，Rust 用 `MessageCard::tuwen`，Node.js 和 Python 用 `MessageCard.tuwen`。除了上述两个链接，还需提供标题 `title`（1–50 个字符）和描述 `description`（1–200 个字符）。用 `segment::card(card)` 或 `segment.card(card)` 包成[消息段](/reference/segments)，再按应用权限发送。

## 公共方法索引

点击任意方法名，直接查看该方法的三端签名。示例省略了创建 Bot 的步骤，下面是各端的调用习惯。

- **Rust** 通常使用 `bot.api().分组().方法().await?`，`Result` 的错误类型为 `SdkError`。网关方法直接在 Bot 上调用，凭证管理用 `bot.auth()`。
- **Node.js** 用 `await bot.api.分组.方法()`，方法名采用 `camelCase`。
- **Python** 用 `await bot.api.分组.方法()`，方法名采用 `snake_case`。
- **请求体** 保留 QQ 平台字段名。接收 `body` 时，Rust 常用 `serde_json::Value`，Node.js 用对象，Python 用字典。具体类型以各方法的签名为准。

请求和返回类型见 [Rust API 源码](https://github.com/Lovely-02/qqbot-sdk-rs/tree/main/packages/core/src/api)、[Node.js BotApi 声明](https://github.com/Lovely-02/qqbot-sdk-rs/blob/main/packages/npm/src/api.ts) 和 [Python API 定义](https://github.com/Lovely-02/qqbot-sdk-rs/blob/main/packages/python/python/qqbot_sdk_python/api.py)。平台接口字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

<ReferenceFilter label="筛选 API 方法" placeholder="输入分组或方法，如 replyGroup">

### 机器人 · `bot`

[查看 `bot` 分组示例](/api/bot#调用示例) · Rust 的 `gateway_*` 方法直接在 Bot 上调用。

| Rust | Node.js | Python |
| --- | --- | --- |
| [`me`](/api/bot#me) | [`me`](/api/bot#me) | [`me`](/api/bot#me) |
| [`guilds`](/api/bot#guilds) | [`guilds`](/api/bot#guilds) | [`guilds`](/api/bot#guilds) |
| [`create_dm`](/api/bot#create-dm) | [`createDm`](/api/bot#create-dm) | [`create_dm`](/api/bot#create-dm) |
| [`gateway_url`](/api/bot#gateway-url) | [`gatewayUrl`](/api/bot#gateway-url) | [`gateway_url`](/api/bot#gateway-url) |
| [`gateway_url_bot`](/api/bot#gateway-url-bot) | [`gatewayUrlBot`](/api/bot#gateway-url-bot) | [`gateway_url_bot`](/api/bot#gateway-url-bot) |
| [`gateway_bot`](/api/bot#gateway-bot) | [`gatewayBot`](/api/bot#gateway-bot) | [`gateway_bot`](/api/bot#gateway-bot) |

### 子频道 · `channels`

[查看 `channels` 分组示例](/api/channels#调用示例)

| Rust | Node.js | Python |
| --- | --- | --- |
| [`get`](/api/channels#get) | [`get`](/api/channels#get) | [`get`](/api/channels#get) |
| [`list`](/api/channels#list) | [`list`](/api/channels#list) | [`list`](/api/channels#list) |
| [`update`](/api/channels#update) | [`update`](/api/channels#update) | [`update`](/api/channels#update) |
| [`delete`](/api/channels#delete) | [`delete`](/api/channels#delete) | [`delete`](/api/channels#delete) |
| [`create_announcement`](/api/channels#create-announcement) | [`createAnnouncement`](/api/channels#create-announcement) | [`create_announcement`](/api/channels#create-announcement) |
| [`delete_announcement`](/api/channels#delete-announcement) | [`deleteAnnouncement`](/api/channels#delete-announcement) | [`delete_announcement`](/api/channels#delete-announcement) |
| [`audio_control`](/api/channels#audio-control) | [`audioControl`](/api/channels#audio-control) | [`audio_control`](/api/channels#audio-control) |
| [`enable_mic`](/api/channels#enable-mic) | [`enableMic`](/api/channels#enable-mic) | [`enable_mic`](/api/channels#enable-mic) |
| [`disable_mic`](/api/channels#disable-mic) | [`disableMic`](/api/channels#disable-mic) | [`disable_mic`](/api/channels#disable-mic) |
| [`list_threads`](/api/channels#list-threads) | [`listThreads`](/api/channels#list-threads) | [`list_threads`](/api/channels#list-threads) |
| [`get_thread`](/api/channels#get-thread) | [`getThread`](/api/channels#get-thread) | [`get_thread`](/api/channels#get-thread) |
| [`create_thread`](/api/channels#create-thread) | [`createThread`](/api/channels#create-thread) | [`create_thread`](/api/channels#create-thread) |
| [`delete_thread`](/api/channels#delete-thread) | [`deleteThread`](/api/channels#delete-thread) | [`delete_thread`](/api/channels#delete-thread) |
| [`list_pins`](/api/channels#list-pins) | [`listPins`](/api/channels#list-pins) | [`list_pins`](/api/channels#list-pins) |
| [`pin_message`](/api/channels#pin-message) | [`pinMessage`](/api/channels#pin-message) | [`pin_message`](/api/channels#pin-message) |
| [`unpin_message`](/api/channels#unpin-message) | [`unpinMessage`](/api/channels#unpin-message) | [`unpin_message`](/api/channels#unpin-message) |
| [`create_schedule`](/api/channels#create-schedule) | [`createSchedule`](/api/channels#create-schedule) | [`create_schedule`](/api/channels#create-schedule) |
| [`list_schedules`](/api/channels#list-schedules) | [`listSchedules`](/api/channels#list-schedules) | [`list_schedules`](/api/channels#list-schedules) |
| [`list_schedules_since`](/api/channels#list-schedules-since) | [`listSchedulesSince`](/api/channels#list-schedules-since) | [`list_schedules_since`](/api/channels#list-schedules-since) |
| [`get_schedule`](/api/channels#get-schedule) | [`getSchedule`](/api/channels#get-schedule) | [`get_schedule`](/api/channels#get-schedule) |
| [`update_schedule`](/api/channels#update-schedule) | [`updateSchedule`](/api/channels#update-schedule) | [`update_schedule`](/api/channels#update-schedule) |
| [`delete_schedule`](/api/channels#delete-schedule) | [`deleteSchedule`](/api/channels#delete-schedule) | [`delete_schedule`](/api/channels#delete-schedule) |
| [`add_reaction`](/api/channels#add-reaction) | [`addReaction`](/api/channels#add-reaction) | [`add_reaction`](/api/channels#add-reaction) |
| [`remove_reaction`](/api/channels#remove-reaction) | [`removeReaction`](/api/channels#remove-reaction) | [`remove_reaction`](/api/channels#remove-reaction) |
| [`list_reactions`](/api/channels#list-reactions) | [`listReactions`](/api/channels#list-reactions) | [`list_reactions`](/api/channels#list-reactions) |
| [`recall_message`](/api/channels#recall-message) | [`recallMessage`](/api/channels#recall-message) | [`recall_message`](/api/channels#recall-message) |
| [`message_setting`](/api/channels#message-setting) | [`messageSetting`](/api/channels#message-setting) | [`message_setting`](/api/channels#message-setting) |
| [`online_numbers`](/api/channels#online-numbers) | [`onlineNumbers`](/api/channels#online-numbers) | [`online_numbers`](/api/channels#online-numbers) |
| [`member_permissions`](/api/channels#member-permissions) | [`memberPermissions`](/api/channels#member-permissions) | [`member_permissions`](/api/channels#member-permissions) |
| [`role_permissions`](/api/channels#role-permissions) | [`rolePermissions`](/api/channels#role-permissions) | [`role_permissions`](/api/channels#role-permissions) |
| [`update_member_permissions`](/api/channels#update-member-permissions) | [`updateMemberPermissions`](/api/channels#update-member-permissions) | [`update_member_permissions`](/api/channels#update-member-permissions) |
| [`update_role_permissions`](/api/channels#update-role-permissions) | [`updateRolePermissions`](/api/channels#update-role-permissions) | [`update_role_permissions`](/api/channels#update-role-permissions) |

### 群聊管理 · `groups`

[查看 `groups` 分组示例](/api/groups#调用示例)

| Rust | Node.js | Python |
| --- | --- | --- |
| [`get`](/api/groups#get) | [`get`](/api/groups#get) | [`get`](/api/groups#get) |
| [`announcements`](/api/groups#announcements) | [`announcements`](/api/groups#announcements) | [`announcements`](/api/groups#announcements) |
| [`announcements_page`](/api/groups#announcements-page) | [`announcementsPage`](/api/groups#announcements-page) | [`announcements_page`](/api/groups#announcements-page) |
| [`announcements_request`](/api/groups#announcements-request) | [`announcementsRequest`](/api/groups#announcements-request) | [`announcements_request`](/api/groups#announcements-request) |
| [`bot_state`](/api/groups#bot-state) | [`botState`](/api/groups#bot-state) | [`bot_state`](/api/groups#bot-state) |
| [`upload_file`](/api/groups#upload-file) | [`uploadFile`](/api/groups#upload-file) | [`upload_file`](/api/groups#upload-file) |
| [`members`](/api/groups#members) | [`members`](/api/groups#members) | [`members`](/api/groups#members) |
| [`members_page`](/api/groups#members-page) | [`membersPage`](/api/groups#members-page) | [`members_page`](/api/groups#members-page) |
| [`members_request`](/api/groups#members-request) | [`membersRequest`](/api/groups#members-request) | [`members_request`](/api/groups#members-request) |
| [`join_request_list_request`](/api/groups#join-request-list-request) | [`joinRequestListRequest`](/api/groups#join-request-list-request) | [`join_request_list_request`](/api/groups#join-request-list-request) |
| [`member_blacklist_request`](/api/groups#member-blacklist-request) | [`memberBlacklistRequest`](/api/groups#member-blacklist-request) | [`member_blacklist_request`](/api/groups#member-blacklist-request) |
| [`list_join_approval_strategies_request`](/api/groups#list-join-approval-strategies-request) | [`listJoinApprovalStrategiesRequest`](/api/groups#list-join-approval-strategies-request) | [`list_join_approval_strategies_request`](/api/groups#list-join-approval-strategies-request) |
| [`member`](/api/groups#member) | [`member`](/api/groups#member) | [`member`](/api/groups#member) |
| [`join_request_list`](/api/groups#join-request-list) | [`joinRequestList`](/api/groups#join-request-list) | [`join_request_list`](/api/groups#join-request-list) |
| [`restrict_chat_setting`](/api/groups#restrict-chat-setting) | [`restrictChatSetting`](/api/groups#restrict-chat-setting) | [`restrict_chat_setting`](/api/groups#restrict-chat-setting) |
| [`update_restrict_chat_setting`](/api/groups#update-restrict-chat-setting) | [`updateRestrictChatSetting`](/api/groups#update-restrict-chat-setting) | [`update_restrict_chat_setting`](/api/groups#update-restrict-chat-setting) |
| [`join_request_list_page`](/api/groups#join-request-list-page) | [`joinRequestListPage`](/api/groups#join-request-list-page) | [`join_request_list_page`](/api/groups#join-request-list-page) |
| [`batch_remove_members`](/api/groups#batch-remove-members) | [`batchRemoveMembers`](/api/groups#batch-remove-members) | [`batch_remove_members`](/api/groups#batch-remove-members) |
| [`approve_join_request`](/api/groups#approve-join-request) | [`approveJoinRequest`](/api/groups#approve-join-request) | [`approve_join_request`](/api/groups#approve-join-request) |
| [`member_blacklist`](/api/groups#member-blacklist) | [`memberBlacklist`](/api/groups#member-blacklist) | [`member_blacklist`](/api/groups#member-blacklist) |
| [`member_blacklist_page`](/api/groups#member-blacklist-page) | [`memberBlacklistPage`](/api/groups#member-blacklist-page) | [`member_blacklist_page`](/api/groups#member-blacklist-page) |
| [`update_member_blacklist`](/api/groups#update-member-blacklist) | [`updateMemberBlacklist`](/api/groups#update-member-blacklist) | [`update_member_blacklist`](/api/groups#update-member-blacklist) |
| [`create_join_approval_strategy`](/api/groups#create-join-approval-strategy) | [`createJoinApprovalStrategy`](/api/groups#create-join-approval-strategy) | [`create_join_approval_strategy`](/api/groups#create-join-approval-strategy) |
| [`list_join_approval_strategies`](/api/groups#list-join-approval-strategies) | [`listJoinApprovalStrategies`](/api/groups#list-join-approval-strategies) | [`list_join_approval_strategies`](/api/groups#list-join-approval-strategies) |
| [`list_join_approval_strategies_page`](/api/groups#list-join-approval-strategies-page) | [`listJoinApprovalStrategiesPage`](/api/groups#list-join-approval-strategies-page) | [`list_join_approval_strategies_page`](/api/groups#list-join-approval-strategies-page) |
| [`update_join_approval_strategy`](/api/groups#update-join-approval-strategy) | [`updateJoinApprovalStrategy`](/api/groups#update-join-approval-strategy) | [`update_join_approval_strategy`](/api/groups#update-join-approval-strategy) |
| [`delete_join_approval_strategy`](/api/groups#delete-join-approval-strategy) | [`deleteJoinApprovalStrategy`](/api/groups#delete-join-approval-strategy) | [`delete_join_approval_strategy`](/api/groups#delete-join-approval-strategy) |
| [`execute_join_approval_strategy`](/api/groups#execute-join-approval-strategy) | [`executeJoinApprovalStrategy`](/api/groups#execute-join-approval-strategy) | [`execute_join_approval_strategy`](/api/groups#execute-join-approval-strategy) |
| [`whitelist_join_approval_strategy`](/api/groups#whitelist-join-approval-strategy) | [`whitelistJoinApprovalStrategy`](/api/groups#whitelist-join-approval-strategy) | [`whitelist_join_approval_strategy`](/api/groups#whitelist-join-approval-strategy) |
| [`upload_prepare`](/api/groups#upload-prepare) | [`uploadPrepare`](/api/groups#upload-prepare) | [`upload_prepare`](/api/groups#upload-prepare) |
| [`upload_part_finish`](/api/groups#upload-part-finish) | [`uploadPartFinish`](/api/groups#upload-part-finish) | [`upload_part_finish`](/api/groups#upload-part-finish) |

### 频道管理 · `guilds`

[查看 `guilds` 分组示例](/api/guilds#调用示例)

| Rust | Node.js | Python |
| --- | --- | --- |
| [`get`](/api/guilds#get) | [`get`](/api/guilds#get) | [`get`](/api/guilds#get) |
| [`channels`](/api/guilds#channels) | [`channels`](/api/guilds#channels) | [`channels`](/api/guilds#channels) |
| [`create_channel`](/api/guilds#create-channel) | [`createChannel`](/api/guilds#create-channel) | [`create_channel`](/api/guilds#create-channel) |
| [`create_announcement`](/api/guilds#create-announcement) | [`createAnnouncement`](/api/guilds#create-announcement) | [`create_announcement`](/api/guilds#create-announcement) |
| [`delete_announcement`](/api/guilds#delete-announcement) | [`deleteAnnouncement`](/api/guilds#delete-announcement) | [`delete_announcement`](/api/guilds#delete-announcement) |
| [`api_permissions`](/api/guilds#api-permissions) | [`apiPermissions`](/api/guilds#api-permissions) | [`api_permissions`](/api/guilds#api-permissions) |
| [`request_api_permission`](/api/guilds#request-api-permission) | [`requestApiPermission`](/api/guilds#request-api-permission) | [`request_api_permission`](/api/guilds#request-api-permission) |
| [`roles`](/api/guilds#roles) | [`roles`](/api/guilds#roles) | [`roles`](/api/guilds#roles) |
| [`create_role`](/api/guilds#create-role) | [`createRole`](/api/guilds#create-role) | [`create_role`](/api/guilds#create-role) |
| [`update_role`](/api/guilds#update-role) | [`updateRole`](/api/guilds#update-role) | [`update_role`](/api/guilds#update-role) |
| [`delete_role`](/api/guilds#delete-role) | [`deleteRole`](/api/guilds#delete-role) | [`delete_role`](/api/guilds#delete-role) |
| [`add_member_role`](/api/guilds#add-member-role) | [`addMemberRole`](/api/guilds#add-member-role) | [`add_member_role`](/api/guilds#add-member-role) |
| [`remove_member_role`](/api/guilds#remove-member-role) | [`removeMemberRole`](/api/guilds#remove-member-role) | [`remove_member_role`](/api/guilds#remove-member-role) |
| [`remove_member_role_with_body`](/api/guilds#remove-member-role-with-body) | [`removeMemberRoleWithBody`](/api/guilds#remove-member-role-with-body) | [`remove_member_role_with_body`](/api/guilds#remove-member-role-with-body) |
| [`members`](/api/guilds#members) | [`members`](/api/guilds#members) | [`members`](/api/guilds#members) |
| [`members_page`](/api/guilds#members-page) | [`membersPage`](/api/guilds#members-page) | [`members_page`](/api/guilds#members-page) |
| [`member`](/api/guilds#member) | [`member`](/api/guilds#member) | [`member`](/api/guilds#member) |
| [`remove_member`](/api/guilds#remove-member) | [`removeMember`](/api/guilds#remove-member) | [`remove_member`](/api/guilds#remove-member) |
| [`remove_member_with_options`](/api/guilds#remove-member-with-options) | [`removeMemberWithOptions`](/api/guilds#remove-member-with-options) | [`remove_member_with_options`](/api/guilds#remove-member-with-options) |
| [`role_members`](/api/guilds#role-members) | [`roleMembers`](/api/guilds#role-members) | [`role_members`](/api/guilds#role-members) |
| [`role_members_page`](/api/guilds#role-members-page) | [`roleMembersPage`](/api/guilds#role-members-page) | [`role_members_page`](/api/guilds#role-members-page) |
| [`mute_member`](/api/guilds#mute-member) | [`muteMember`](/api/guilds#mute-member) | [`mute_member`](/api/guilds#mute-member) |
| [`mute_guild`](/api/guilds#mute-guild) | [`muteGuild`](/api/guilds#mute-guild) | [`mute_guild`](/api/guilds#mute-guild) |
| [`mute_members`](/api/guilds#mute-members) | [`muteMembers`](/api/guilds#mute-members) | [`mute_members`](/api/guilds#mute-members) |

### 互动 · `interactions`

[查看 `interactions` 分组示例](/api/interactions#调用示例)

| Rust | Node.js | Python |
| --- | --- | --- |
| [`respond`](/api/interactions#respond) | [`respond`](/api/interactions#respond) | [`respond`](/api/interactions#respond) |

### 素材库 · `materials`

[查看 `materials` 分组示例](/api/materials#调用示例)

| Rust | Node.js | Python |
| --- | --- | --- |
| [`prepare`](/api/materials#prepare) | [`prepare`](/api/materials#prepare) | [`prepare`](/api/materials#prepare) |
| [`complete`](/api/materials#complete) | [`complete`](/api/materials#complete) | [`complete`](/api/materials#complete) |
| [`list`](/api/materials#list) | [`list`](/api/materials#list) | [`list`](/api/materials#list) |
| [`delete`](/api/materials#delete) | [`delete`](/api/materials#delete) | [`delete`](/api/materials#delete) |
| [`upload`](/api/materials#upload) | [`upload`](/api/materials#upload) | [`upload`](/api/materials#upload) |
| [`upload_bytes`](/api/materials#upload-bytes) | [`uploadBytes`](/api/materials#upload-bytes) | [`upload_bytes`](/api/materials#upload-bytes) |

### 菜单 · `menu`

[查看 `menu` 分组示例](/api/menu#调用示例)

| Rust | Node.js | Python |
| --- | --- | --- |
| [`get`](/api/menu#get) | [`get`](/api/menu#get) | [`get`](/api/menu#get) |
| [`put`](/api/menu#put) | [`put`](/api/menu#put) | [`put`](/api/menu#put) |

### 消息与媒体 · `messages`

[查看 `messages` 分组示例](/api/messages#调用示例)

| Rust | Node.js | Python |
| --- | --- | --- |
| [`upload_media_with`](/api/messages#upload-media-with) | [`uploadMediaWith`](/api/messages#upload-media-with) | [`upload_media_with`](/api/messages#upload-media-with) |
| [`upload_media`](/api/messages#upload-media) | [`uploadMedia`](/api/messages#upload-media) | [`upload_media`](/api/messages#upload-media) |
| [`upload_media_bytes`](/api/messages#upload-media-bytes) | [`uploadMediaBytes`](/api/messages#upload-media-bytes) | [`upload_media_bytes`](/api/messages#upload-media-bytes) |
| [`upload_media_url`](/api/messages#upload-media-url) | [`uploadMediaUrl`](/api/messages#upload-media-url) | [`upload_media_url`](/api/messages#upload-media-url) |
| [`upload_media_request`](/api/messages#upload-media-request) | [`uploadMediaRequest`](/api/messages#upload-media-request) | [`upload_media_request`](/api/messages#upload-media-request) |
| [`send_media`](/api/messages#send-media) | [`sendMedia`](/api/messages#send-media) | [`send_media`](/api/messages#send-media) |
| [`send_media_bytes`](/api/messages#send-media-bytes) | [`sendMediaBytes`](/api/messages#send-media-bytes) | [`send_media_bytes`](/api/messages#send-media-bytes) |
| [`send_media_url`](/api/messages#send-media-url) | [`sendMediaUrl`](/api/messages#send-media-url) | [`send_media_url`](/api/messages#send-media-url) |
| [`send_c2c`](/api/messages#send-c2c) | [`sendC2c`](/api/messages#send-c2c) | [`send_c2c`](/api/messages#send-c2c) |
| [`reply_c2c`](/api/messages#reply-c2c) | [`replyC2c`](/api/messages#reply-c2c) | [`reply_c2c`](/api/messages#reply-c2c) |
| [`send_group`](/api/messages#send-group) | [`sendGroup`](/api/messages#send-group) | [`send_group`](/api/messages#send-group) |
| [`reply_group`](/api/messages#reply-group) | [`replyGroup`](/api/messages#reply-group) | [`reply_group`](/api/messages#reply-group) |
| [`send_channel`](/api/messages#send-channel) | [`sendChannel`](/api/messages#send-channel) | [`send_channel`](/api/messages#send-channel) |
| [`reply_channel`](/api/messages#reply-channel) | [`replyChannel`](/api/messages#reply-channel) | [`reply_channel`](/api/messages#reply-channel) |
| [`send_dm`](/api/messages#send-dm) | [`sendDm`](/api/messages#send-dm) | [`send_dm`](/api/messages#send-dm) |
| [`reply_dm`](/api/messages#reply-dm) | [`replyDm`](/api/messages#reply-dm) | [`reply_dm`](/api/messages#reply-dm) |
| [`delete_channel`](/api/messages#delete-channel) | [`deleteChannel`](/api/messages#delete-channel) | [`delete_channel`](/api/messages#delete-channel) |
| [`delete_c2c`](/api/messages#delete-c2c) | [`deleteC2c`](/api/messages#delete-c2c) | [`delete_c2c`](/api/messages#delete-c2c) |
| [`delete_group`](/api/messages#delete-group) | [`deleteGroup`](/api/messages#delete-group) | [`delete_group`](/api/messages#delete-group) |
| [`delete_dm`](/api/messages#delete-dm) | [`deleteDm`](/api/messages#delete-dm) | [`delete_dm`](/api/messages#delete-dm) |

### 指令面板 · `panels`

[查看 `panels` 分组示例](/api/panels#调用示例)

| Rust | Node.js | Python |
| --- | --- | --- |
| [`list_with_options`](/api/panels#list-with-options) | [`listWithOptions`](/api/panels#list-with-options) | [`list_with_options`](/api/panels#list-with-options) |
| [`list`](/api/panels#list) | [`list`](/api/panels#list) | [`list`](/api/panels#list) |
| [`create`](/api/panels#create) | [`create`](/api/panels#create) | [`create`](/api/panels#create) |
| [`get`](/api/panels#get) | [`get`](/api/panels#get) | [`get`](/api/panels#get) |
| [`update`](/api/panels#update) | [`update`](/api/panels#update) | [`update`](/api/panels#update) |
| [`delete`](/api/panels#delete) | [`delete`](/api/panels#delete) | [`delete`](/api/panels#delete) |
| [`update_target`](/api/panels#update-target) | [`updateTarget`](/api/panels#update-target) | [`update_target`](/api/panels#update-target) |

### 好友与单聊 · `users`

[查看 `users` 分组示例](/api/users#调用示例)

| Rust | Node.js | Python |
| --- | --- | --- |
| [`get`](/api/users#get) | [`get`](/api/users#get) | [`get`](/api/users#get) |
| [`send_stream`](/api/users#send-stream) | [`sendStream`](/api/users#send-stream) | [`send_stream`](/api/users#send-stream) |
| [`me`](/api/users#me) | [`me`](/api/users#me) | [`me`](/api/users#me) |
| [`guilds`](/api/users#guilds) | [`guilds`](/api/users#guilds) | [`guilds`](/api/users#guilds) |
| [`upload_file`](/api/users#upload-file) | [`uploadFile`](/api/users#upload-file) | [`upload_file`](/api/users#upload-file) |
| [`upload_prepare`](/api/users#upload-prepare) | [`uploadPrepare`](/api/users#upload-prepare) | [`upload_prepare`](/api/users#upload-prepare) |
| [`upload_part_finish`](/api/users#upload-part-finish) | [`uploadPartFinish`](/api/users#upload-part-finish) | [`upload_part_finish`](/api/users#upload-part-finish) |
| [`send_stream_message`](/api/users#send-stream-message) | [`sendStreamMessage`](/api/users#send-stream-message) | [`send_stream_message`](/api/users#send-stream-message) |

### 工具 · `utility`

[查看 `utility` 分组示例](/api/utility#调用示例)

| Rust | Node.js | Python |
| --- | --- | --- |
| [`generate_url_link`](/api/utility#generate-url-link) | [`generateUrlLink`](/api/utility#generate-url-link) | [`generate_url_link`](/api/utility#generate-url-link) |

### 鉴权 · `auth`

[查看 `auth` 分组示例](/api/auth#调用示例) · Rust 使用 `bot.auth()`，Node.js 和 Python 使用 `bot.auth`。

| Rust | Node.js | Python |
| --- | --- | --- |
| [`token`](/api/auth#token) | [`token`](/api/auth#token) | [`token`](/api/auth#token) |
| [`invalidate`](/api/auth#invalidate) | [`invalidate`](/api/auth#invalidate) | [`invalidate`](/api/auth#invalidate) |
| [`app_id`](/api/auth#app-id) | [`appId`](/api/auth#app-id) | [`app_id`](/api/auth#app-id) |

</ReferenceFilter>

::: tip 频道撤回提示
默认使用 [`messages.delete_channel`](/api/messages#delete-channel) 撤回子频道消息。还需要控制是否隐藏提示时，使用 [`channels.recall_message`](/api/channels#recall-message)。
:::

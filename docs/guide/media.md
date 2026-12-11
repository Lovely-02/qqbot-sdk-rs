# 富媒体专题 · 图片、语音、视频和文件

先确认目标会话，再选择媒体入口。图片素材库与聊天发送用的媒体记录有各自的响应和用途。

| 任务 | 对应入口 | 得到什么 |
| --- | --- | --- |
| 群聊或单聊立即回复图片、语音、视频或文件 | 将 `segment.image/audio/video/file` 直接传给 `reply` | SDK 先上传，后发送 |
| 上传后稍晚发送 | `messages.upload_media*` / `uploadMedia*` | 含 `file_info` 和时效的媒体数据 |
| 为 Markdown 管理可复用图片 | `materials.upload` / `upload_bytes` / `uploadBytes` | 素材图片 ID 和 URL |
| 发送子频道图片 | 传图片段给频道消息入口 | 由 SDK 走子频道的图片发送流程 |

## 1. 使用事件回复本地图片

在群聊或单聊消息监听器中运行下列代码。把 `hello.png` 放在程序运行目录。

::: code-group

~~~rust [Rust]
event.reply(qqbot_sdk_rs::segment::image("hello.png")).await?;
~~~

~~~js [Node.js]
import { segment } from 'qqbot-sdk-js';

await event.reply(segment.image('hello.png'));
~~~

~~~python [Python]
from qqbot_sdk_python import segment

await event.reply(segment.image("hello.png"))
~~~

:::

媒体段还可接收平台能访问的 URL。传本地字节时使用 `image_bytes`、`audio_bytes` 等对应方法。SDK 发送富媒体时一条结构化消息最多包含一个媒体段。需要上传的媒体直接交给 `send` 或 `reply`，构建请求对象时不会执行上传。

## 2. 先上传到群会话

假设 `url` 是可用于本会话上传的 PNG 图片 URL，`group_openid` 来自同一 Bot。类型 `1` 表示图片，最后的 `false` 表示上传时不直接发送消息。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::{MediaTarget, segment};

let media = bot.api().messages()
    .upload_media_url(MediaTarget::Group(group_openid), 1, url, false)
    .await?;
event.reply(segment::media(media)).await?;
~~~

~~~js [Node.js]
const media = await bot.api.messages.uploadMediaUrl(
  { kind: 'group', id: groupOpenid }, 1, url, false,
);
await event.reply(segment.media(media));
~~~

~~~python [Python]
media = await bot.api.messages.upload_media_url(
    {"kind": "group", "id": group_openid}, 1, url, False,
)
await event.reply(segment.media(media))
~~~

:::

上传成功后核对媒体时效。用同一 Bot 和适当的会话上传及发送，群聊和单聊各有自己的上传接口。发生 URL 抓取错误时，可改用 SDK 的字节上传入口。[消息接口](../api/messages)

## 3. 上传 Markdown 图片素材

如果计划按机器人维护素材列表，使用 [素材 API](../api/materials)。高层上传会校验文件、申请任务、直传对象存储并确认，返回图片 URL、预览地址和时效。需要控制各步骤时，保留接口返回的素材 ID 与上传确认所需的 ETag。

## 发送失败时检查

- 看到本地读取失败，先确认进程工作目录、文件路径和权限。
- 看到上传和发送都需要 HTTP 权限，分别查两个步骤的业务错误。
- 看到媒体过期，重新上传以取得有效的 `file_info`。
- 若回复仍失败，先用相同回调回复纯文本确认会话、ID 和权限。[运行与排错](./operations)

# 🖼️ 富媒体专题 · 图片、语音、视频和文件 {#富媒体专题-·-图片、语音、视频和文件}

想把 `pong` 换成一张可爱的表情图？先看消息要发到哪里。同样一张图片，群聊、频道和 Markdown 素材库用的上传方式不同。

| 要做的事 | 选择这个入口 | 结果 |
| --- | --- | --- |
| 在群聊或好友单聊里直接回复 | `reply` 加 `image`、`video`、`audio` 或 `file` | SDK 上传后发送 |
| 先上传，稍后再发送 | [消息上传接口](/api/messages#上传富媒体) | 得到含 `file_info` 的媒体对象 |
| 在文字子频道里发图片 | `image` 传网络地址或本地图片 | 远程图片用 URL，本地图片走 `file_image` |
| 在频道私信里发图片 | `image` 传 HTTP(S) 地址 | 也可以传本地图片，平台决定是否接受 |
| 在 Markdown 中复用图片 | [图片素材 API](/api/materials) | 得到机器人素材 ID 和素材引用 |

消息体只有一个 `media` 字段。组合多个媒体段时，SDK 使用最后一个来源，只上传选中的文件。需要发送多个文件时请分别发送。调用 `sendMedia`、`sendMediaBytes`、`sendMediaUrl` 或相应的 Rust、Python 方法时，显式上传的文件优先。附带 `raw` 请求体时，SDK 写入上传得到的 `media.file_info`，保留已有的 `msg_type`，缺省时填入 `7`。

## 1. 使用事件回复本地图片

把 `hello.png` 放进启动程序时的工作目录。在[群聊](/events/group)或[好友单聊](/events/single)的消息回调里替换回复语句。Node.js 的 `import` 放在模块顶部。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::segment;

event.reply(segment::image("hello.png")).await?;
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

有公开图片地址时，直接把文件路径换成 HTTP(S) 地址。如果图片已经存在内存里，使用 `image_bytes`。音频、视频和文件也有对应的 `audio_bytes`、`video_bytes` 和 `file_bytes`。

::: tip 🍡 一次只放一份附件
在群聊和单聊里，图片等富媒体本身就是消息正文。想附上说明文字时，分开发送。把待上传的媒体段直接交给 `send` 或 `reply`，只构造 `MessageRequest` 不会触发上传。
:::

## 2. 先上传到群会话

在群聊监听器里，从当前事件取出群 OpenID，准备一个 QQ 平台可以访问的图片地址 `url`。这里选择图片类型 `1`，将 `srv_send_msg` 设为 `false`（Python 用 `False`），等上传完成后再调用 `reply`。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::{MediaTarget, segment};

let Some(group_openid) = event.data["group_openid"].as_str() else {
    return Ok(());
};
let media = event.bot().api().messages()
    .upload_media_url(MediaTarget::Group(group_openid), 1, url, false)
    .await?;
event.reply(segment::media(media)).await?;
~~~

~~~js [Node.js]
import { segment } from 'qqbot-sdk-js';

const groupOpenid = event.data.group_openid;
if (!groupOpenid) throw new Error('缺少群 OpenID');
const media = await event.bot.api.messages.uploadMediaUrl(
  { kind: 'group', id: groupOpenid }, 1, url, false,
);
await event.reply(segment.media(media));
~~~

~~~python [Python]
from qqbot_sdk_python import segment

group_openid = event["data"]["group_openid"]
media = await event.bot.api.messages.upload_media_url(
    {"kind": "group", "id": group_openid}, 1, url, False,
)
await event.reply(segment.media(media))
~~~

:::

| 文件类型 | 图片 | 视频 | 语音 | 文件 |
| --- | --- | --- | --- | --- |
| `file_type` | `1` | `2` | `3` | `4` |

将返回的**整个媒体对象**传给 `media` 消息段，在同一 Bot 和目标会话内使用。若延迟发送，要同时检查媒体有效期 `ttl` 和[被动回复的时效](/guide/message-format#区分引用与被动回复)。

## 3. 上传 Markdown 图片素材

需要长期管理图片时，使用[素材上传示例](/reference/api#素材图片与图文卡片)。`materials.upload` 负责计算文件哈希、申请上传、直传和确认。

- `image_id` 用于管理素材，`url` 用于 Markdown，`preview_url` 只作临时预览。
- 如果自行拆分上传步骤，记得保留对象存储返回的 ETag，完成确认时要用。
- [图文卡片](/guide/message-controls#ark、embed-与图文卡片)要求 HTTPS 图片地址，不接受 `qqbot-media://` 素材引用。

## 发送失败时检查

1. **本地读取失败** · 检查程序工作目录、文件名和读取权限。
2. **平台拉取失败** · 确认图片地址可访问，或改用字节上传。
3. **上传成功，发送失败** · 检查目标会话、媒体时效与发送权限。媒体过期时重新上传。
4. **连文本都发不出去** · 回到[运行与排错](/guide/operations)，先验证测试范围和回复上下文。

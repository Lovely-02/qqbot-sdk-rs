---
outline: 2
---

# 🖼️ Markdown 图片素材 {#markdown-图片素材}

把需要反复使用的 Markdown 图片放进机器人素材库。用 [`upload`](#upload) 一次完成申请、上传和确认。发送聊天附件时，请走[会话富媒体](/guide/media)流程。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().materials()` | `bot.api.materials` | `bot.api.materials` |

## 上传前的小检查

- 图片大小必须大于零且不超过 **10 MiB**。支持 PNG、JPEG、GIF 和 WebP，扩展名要和 MIME 类型匹配。
- 手动上传时，先调 [`prepare`](#prepare)，向 `presigned_url` 发起 PUT，再把响应的 ETag 去掉引号，作为 `md5` 传给 [`complete`](#complete)。
- 上传成功后，Markdown 使用 `url`，临时预览使用 `preview_url`，后续删除素材使用 `image_id`。`ttl` 的单位是秒。

::: tip 🌷 给图片选对位置
Markdown 支持 `qqbot-media://` 素材引用。[图文卡片](/reference/api#素材图片与图文卡片)的 `pic_url` 要用 HTTPS 图片地址。
:::

## 调用示例

查询素材库第一页。返回的 `images` 按上传时间倒序排列。把 `next_cursor` 传给下一次 `list`，游标为空时就翻到最后一页了。

::: code-group

~~~rust [Rust]
let page = bot.api().materials().list(None).await?;
~~~

~~~js [Node.js]
const page = await bot.api.materials.list();
~~~

~~~python [Python]
page = await bot.api.materials.list()
~~~

:::

[从本地上传图片](/reference/api#素材图片与图文卡片) · [富媒体选择](/guide/media)

## 方法与参数

[三端方法对照](/reference/api#公共方法索引) · [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

### `prepare`

申请图片上传任务。

- Rust · `prepare(request: &ImageUploadRequest) -> Result<ImageUploadPreparation>`。
- Node.js · `prepare(request: ImageUploadRequestFields): Promise<ImageUploadPreparationFields>`。
- Python · `prepare(request: ImageUploadRequestFields) -> ImageUploadPreparationFields`。
- 返回 · 素材上传申请。

### `complete`

完成上传，获取 `qqbot-media://` 引用。

- Rust · `complete(request: &ImageUploadCompletion) -> Result<MaterialImage>`。
- Node.js · `complete(request: ImageUploadCompletionFields): Promise<MaterialImageFields>`。
- Python · `complete(request: ImageUploadCompletionFields) -> MaterialImageFields`。
- 返回 · 图片素材 ID、URL、预览地址和时效。

### `list`

查询有效素材。Rust 首页传 `None`，Node.js 与 Python 可省略游标。

- Rust · `list(cursor: Option<&str>) -> Result<MaterialImagePage>`。
- Node.js · `list(cursor?: string | null): Promise<MaterialImagePageFields>`。
- Python · `list(cursor: str | None = None) -> MaterialImagePageFields`。
- 返回 · 图片数据与下一页游标。

### `delete`

删除素材并释放配额，引用立即失效，已发送消息不受影响。

- Rust · `delete(image_id: &str) -> Result<()>`。
- Node.js · `delete(image_id: string): Promise<void>`。
- Python · `delete(image_id: str) -> None`。
- 返回 · 无响应数据。

### `upload`

申请、直传并完成图片上传，返回可用于 Markdown 的素材引用。

- Rust · `upload(file_name: &str, content_type: &str, data: &[u8]) -> Result<MaterialImage>`。
- Node.js · `upload(file_name: string, content_type: string, source: UploadSource): Promise<MaterialImageFields>`。
- Python · `upload(file_name: str, content_type: str, source: bytes) -> MaterialImageFields`。
- 返回 · 图片素材 ID、URL、预览地址和时效。

### `upload_bytes`

使用已有的字节缓冲区直传图片。持有 `Vec<u8>` 时可传入 `data.into()`。

- Rust · `upload_bytes(file_name: &str, content_type: &str, data: Bytes) -> Result<MaterialImage>`。
- Node.js · `uploadBytes(file_name: string, content_type: string, source: Buffer): Promise<MaterialImageFields>`。
- Python · `upload_bytes(file_name: str, content_type: str, source: bytes) -> MaterialImageFields`。
- 返回 · 图片素材 ID、URL、预览地址和时效。

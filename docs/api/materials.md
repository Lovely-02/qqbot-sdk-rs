---
outline: 2
---

# Markdown 图片素材

素材库以机器人为单位。`upload` 封装申请、PUT 直传和完成确认。手工上传需保留对象存储返回的 ETag，用于确认完成。SDK 验证扩展名与 MIME 一致，支持非空、大小不超过 10 MiB 的 PNG、JPEG、GIF、WebP；`next_cursor` 为空表示末页。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().materials()` | `bot.api.materials` | `bot.api.materials` |

## 调用示例

在已创建 Bot 的异步上下文中运行。将示例中的 ID 与请求正文换成实际数据。

::: code-group

~~~rust [Rust]
let result = bot.api().materials().list(None).await?;
~~~

~~~js [Node.js]
const result = await bot.api.materials.list();
~~~

~~~python [Python]
result = await bot.api.materials.list()
~~~

:::

[读取本地图片并上传](../reference/api#素材图片与图文卡片) · [富媒体选择](../guide/media)

## 方法与参数

签名省略了方法接收者。Rust 的 `Result` 错误类型为 `SdkError`。对于接收 `body` 的方法，请求字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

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

查询有效素材；首页传 `None`，之后使用 `next_cursor` 翻页。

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

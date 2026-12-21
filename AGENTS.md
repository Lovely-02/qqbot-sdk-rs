# qqbot-sdk-rs · AIGC 文档维护约束

本文件供在 `docs` 分支工作的 AI 编码助手、文档生成工具和审查者使用。放在分支根目录，不放进 VitePress 内容目录。用户明确交代的任务范围和格式优先。涉及 SDK 代码时，同时查阅对应代码分支根目录的 `AGENTS.md`。

## 1. 文档归属与工作区

- **不要修改任何 README**。根 README、各语言包 README、文档分支 README 均保持原样。不要把安装步骤、接口表、迁移说明、开发指南或临时说明写回 README。
- **功能文档全部维护在 `docs` 分支的 `docs/` 下**。`main` 是 SDK 实现所在分支，`docs` 是文档站所在分支。磁盘上的同名目录不代表 Git 分支。
- 修改前执行 `git branch --show-current`、`git status -sb`、`git worktree list`，确认目录和用户已有改动。进入已有的文档工作区，避免在有改动的主分支直接切换。保留用户未提交与已暂存内容。
- 按功能、会话和使用场景组织文档。**不写“从某个旧版本迁移”一类标题、导航、提示框或对照章节**。直接说明当前怎么用、参数含义和实际行为。发布历史由代码仓库的发布记录管理。
- 主分支和文档分支分别提交。不要把 Cargo 工程、原生扩展、脚本副本、构建结果或整份 SDK 源码复制进文档站。维护约束不加入侧边栏、首页、搜索结果或公开教程。

## 2. 先确定事实，再落笔

1. 记下所对照的代码提交。若用户要求按照本地尚未提交的改动写文档，直接检查相应工作区的文件与差异。`git show main:路径` 只会读取已提交版本。
2. 确定页面面向已发布版本还是开发中的功能。涉及安装和可用性时核对发布记录及目标包实际状态。未经证实不要声称 npm、PyPI 或 Cargo 均已上线。
3. 协议变化查阅 [官方更新日志](https://bot.q.qq.com/wiki/develop/api-v2/changelog.html) 和对应的接口、字段、事件页面。区分平台承诺、SDK 实现、测试观察和推测。平台条件有差异时给出具体页面链接和适用范围。
4. 公开调用方式以三端实际导出、签名和测试为依据。生成的 API 文件适合查方法名与参数，核心代码和模拟请求断言用于确认最终载荷。不能仅凭另一个语言版本猜名称。
5. 官方没举例、入口移动、历史文档残缺或某个账号遇到权限错误，都不足以证明功能下线。不能确定时明确说明证据缺口，先完成已确认的部分。
6. 如果 SDK 与平台说明冲突，分别说明当前 SDK 会发送什么、平台可能返回什么。发现代码问题时按用户授权回到代码工作区处理，不在示例里虚构尚未实现的方法。

### 跨分支核对入口

下列路径相对于代码工作区根目录。只读核对即可，切勿把它们当作本站的路由。

| 需要确认的内容 | 代码来源 |
| --- | --- |
| Rust 方法及类型 | `packages/core/src/api/`、`packages/core/src/models.rs`、`packages/rust/src/lib.rs` |
| Node.js 方法及公开类型 | `packages/npm/src/api.ts`、`index.ts`、`segment.ts` 和同目录的生成模型 |
| Python 方法及公开类型 | `packages/python/python/qqbot_sdk_python/` 内的 `api.py`、`__init__.py`、`_native.pyi`、`segment.py`、`event_models.py` |
| 消息最终格式 | `packages/core/src/segment.rs`、`packages/core/src/api/message/`、`packages/core/src/reply.rs` |
| 事件名、别名和运行时能力 | `packages/core/src/events/topics.rs`、`packages/core/src/binding_event/models.rs`、`packages/core/src/events/` |
| 错误、重试和字段映射 | `packages/core/src/client/request.rs`、`packages/core/src/http.rs`、`packages/core/src/response.rs`、两端的 `src/bridge.rs` |
| 可运行示例与断言 | `packages/rust/examples/`、`packages/npm/tests/`、`packages/python/tests/` 和相关 Rust 测试 |

## 3. 按变化选择页面

每个主题先选一个主说明页，其他位置给简短说明和深链接。避免多处复制同一段长教程。根据实际影响更新下表对应页面，不为一次小改动重写整站。

| 变化 | 主说明 | 连带核对 |
| --- | --- | --- |
| 新手接入、控制台配置、完整项目 | `docs/guide/index.md`、`console.md`、`projects.md` | 各语言的 `index.md`、`project.md` 和首页入口 |
| Bot 配置、WebSocket、Webhook、凭据与排障 | `docs/guide/configuration.md`、`webhook.md`、`operations.md` | `docs/api/auth.md`、`docs/api/bot.md`、各端事件指南 |
| 消息发送、回复、引用、撤回 | `docs/api/messages.md`、`docs/guide/message-format.md` | `docs/reference/api.md`、`docs/reference/segments.md`、各端 `messages.md` |
| Markdown、按钮、提及、卡片和指令 | `docs/guide/message-controls.md` | 消息段速查、互动事件、互动确认、三端消息示例 |
| 图片、富媒体、素材上传 | `docs/guide/media.md`、`docs/api/materials.md` | 消息上传方法、材料返回值、绑定中的文件来源与错误 |
| 群、频道、成员、菜单和面板 | `docs/api/` 里的相应分组页、`docs/guide/management.md` | API 总索引、相关事件页、权限和错误说明 |
| 事件新增、变更或下线 | `docs/events/` 中对应会话页、`docs/reference/events.md` | Intents、订阅主题、载荷、上下文方法、各端 `events.md` |
| 语言独有入口和绑定差异 | `docs/rust/`、`docs/node/`、`docs/python/`、`docs/reference/bindings.md` | 返回类型、同步与异步差异、导入方式、真实运行条件 |
| 新页面、改名、删除或重排 | `docs/.vitepress/config.mts`、关联索引 | 首页卡片、侧边栏、上下一页、深链接和站内搜索 |

## 4. 内容质量与示例

### 写给 SDK 使用者

- 用简体中文，开头先说明用户要完成的操作和前置条件。沿用相邻页面的标题层级、专名和提示样式。避免空泛介绍、营销用语、版本流水账和“本次 AI 修改了”等过程记录。
- 接口页说明适用会话、调用入口、参数位置与类型、必填条件、单位、返回对象、错误及副作用。参数多时使用表格。先给最短可用写法，再列必要的变体和边界。
- 说明 SDK 自动补齐的值、用户必须提供的值、平台负责判断的条件。区分缺省、`null`、空字符串、`false` 和 `0`。ID、时间戳、游标、序号和位掩码不能只按字段名猜类型。
- 事件页对照原始事件名、订阅别名、父主题、Intents、接入方式、关键字段和可调用的方法。说明多监听器可能重复处理同一事件，明确回复和确认各自的作用。
- 排障页围绕现象、可观测证据、排查顺序与解决办法组织。注明 HTTP 状态、平台业务码和追踪 ID 如何获取。不要推荐无上限重试、关闭验签或打印完整敏感请求。

### 三端示例

- 公共能力尽可能给出 Rust、Node.js、Python 对照。VitePress 使用 `::: code-group`，语言标签沿用 `~~~rust [Rust]`、`~~~js [Node.js]`、`~~~python [Python]`，每段独立闭合，最后用 `:::` 结束代码组。使用 TypeScript 语法时正确标注语言。
- 同组示例完成同一任务，使用同一类会话和等价参数。核对 Rust 的模块导入、借用、`.await`、错误传播，Node.js 的模块系统、Promise 和方法大小写，Python 的包名、类型与协程。
- 片段依赖已有 `bot`、事件对象或异步函数时，明确上下文并链接到完整示例。独立项目示例提供依赖、环境变量、启动方式和预期结果。不要用省略号代替关键调用。
- 示例只用环境变量、合成 ID 和无敏感信息的模拟数据。说明上传、主动发送、撤回和管理操作的实际影响。默认用本地模拟服务验证，未经授权不运行真实业务请求。
- 同时检查成功与错误路径。没有执行过示例时，准确说明做的是静态核对、类型检查还是构建检查。VitePress 构建通过无法证明某段 SDK 代码可运行。

### 必须防止的历史误写

| 容易写错 | 正确处理 |
| --- | --- |
| 格式变更被写成方法删除 | 区分 `segment.at` 等调用入口和最终提及标签。按当下实现展示，清理过时语法示例 |
| Ark 被描述为频道专属 | 覆盖好友单聊、群聊以及频道路径。单聊和群聊结构化请求缺省时使用 `msg_type = 3`，频道不自动套用该类型 |
| 配额或权限被写成 SDK 拦截 | 平台负责接口权限和业务限额，SDK 不提供 Bot 全局 QPS 配置。独立限频工具只有使用者显式调用才生效 |
| 单聊和频道私信混用 | 单聊使用用户 OpenID，群聊使用群 OpenID，子频道使用 `channel_id`，频道私信使用私信会话的 `guild_id` |
| 混淆四类消息标识 | 明确内层消息 ID、外层事件 ID、引用目标与发送结果 ID 的来源。缺少回复依据可能按主动发送处理 |
| 原生透传与结构化补齐混用 | 普通 `raw` 由调用方提供完整对象。显式上传并发送时还会写入媒体结果。说明单个 `media` 字段下多段输入的选择规则 |
| 上传结果通用化 | 区分会话富媒体的 `file_info`、频道图片及 Markdown 素材。分别说明可复用的字段、来源和适用接口 |
| 把过期参数写成兼容入口 | 同时搜索配置表、示例、排障页、参考表、首页和导航。删除已经移除的参数写法，不新增迁移页 |

## 5. VitePress 结构与链接

- 优先保留已有页面路径和显式锚点。改变标题前搜索所有引用，必要时使用 `{#稳定锚点}` 保留原地址。删除页面时同时清理索引和入口，避免出现孤立页面。
- 站内路径按现有风格使用 `/guide/…`、`/api/…`、`/events/…` 等。站点的 `base` 是 `/qqbot-sdk-rs/`，避免在 Markdown 链接里重复拼接。主题内资源按已有的基路径处理方式引用。
- 模板标签和 JSON 示例放在内联代码或代码块中，特别注意尖括号、花括号、表格竖线与 Vue 插值。检查提示容器闭合、代码组名称、表格列数和同页锚点重复。
- 维护 `docs/reference/api.md`、`events.md`、`segments.md` 时按当前接口与事件清单核对总数、分组、别名和跳转。不得按旧统计手填数字。保留 `ReferenceFilter.vue` 依赖的分组标题和表格层级，验证输入、清空、空结果和锚点跳转。
- 普通内容改动不要重做主题。触及 `docs/.vitepress/theme/` 时检查桌面与移动布局、深浅色、导航、键盘操作、代码复制和长表格滚动。组件需兼容静态构建，浏览器专属 API 在合适的生命周期调用。

## 6. 验证、提交与部署

### 本地检查

在文档分支工作区根目录使用 `package.json` 支持的 Node.js。首次安装或锁文件变化时运行 `npm ci`，已有可用依赖可直接构建。

~~~sh
git status -sb
npm run docs:build
git diff --check
~~~

- 需要交互复查时使用 `npm run docs:dev`。需要核对生成站点时先构建，再使用 `npm run docs:preview`。从终端输出确认实际地址和端口。
- 检查 `docs/.vitepress/dist/` 的站内页面与锚点。解析链接时考虑相对路径、站点基路径、目录首页、URL 编码、查询参数和片段。对带 `#` 的目标检查对应页面是否存在实际 ID。不要放宽死链检查来掩盖问题。
- 逐页核对这次修改的导航入口、正文、示例、返回字段和关联页。新文件也要检查，单独运行 `git diff` 看不到未跟踪文件。不能把本地构建成功等同于线上部署成功。

### 提交与推送

- 复核 `git diff --stat`、`git diff --cached` 和 `git status -sb`。确保没有 README、构建产物、依赖目录、密钥、私有链接和无关改动。只暂存本次目标文件，再执行 `git diff --cached --check`。
- 用户要求提交时，沿用 `docs: 中文摘要`。按功能说明变化，不写旧版本迁移标题。只要求本地提交时不推送，要求推送文档时确认目标为 `origin/docs`。
- 推送前对照远端最新提交，保护其他人的更新。禁止强推。`.github/workflows/deploy.yml` 在推送 `docs` 后构建并部署 GitHub Pages，勿手工提交 `dist/` 或覆盖发布分支。
- 推送后核对 `git ls-remote --heads origin docs` 与本地提交号。用户要求确认上线时，再检查对应部署任务和实际页面。报告具体改了哪些内容、哪些示例已经验证、是否仍有待核实的事项。

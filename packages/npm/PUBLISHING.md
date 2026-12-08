# npm 发布工房：把小助手送到大家手里 📦

本项目使用 Release Please 管理统一版本，并在发布前构建五个平台的原生模块。主包 `qqbot-sdk-js` 和五个平台子包仅在 [npmjs.com](https://www.npmjs.com/package/qqbot-sdk-js) 公开发布。

统一发版涵盖 crates.io、npmjs.com 和 PyPI。Python 的发布配置见 [Python SDK 指南](../python/README.md#发布到-pypi)。每个原生 `.node` 文件随对应的平台子包发布。工作流中的 `native-*` artifacts 用于在构建和发布 job 之间传递文件。

## 自动发布链路 📦

1. 将符合 Conventional Commits 的提交合并到 `main`，例如 `feat(npm): 增加群聊自动回复`。
2. `.github/workflows/release.yml` 运行 Release Please，创建统一版本 PR，更新 core、Rust 入口、Node.js 绑定、npm 包、全部本地包锁文件及根目录 VERSION、CHANGELOG 和 manifest。
3. 合并版本 PR 后，Release Please 创建 `qqbot-sdk-rs-vX.Y.Z` 标签和 GitHub Release。
4. 同一次工作流按标签检出源码，在 Windows、Linux 和 macOS runner 上构建原生模块。
5. Rust 发布 job 先发布共享的 `qqbot-sdk-core`，再发布同一标签的 `qqbot-sdk-rs` 到 crates.io。npm 发布 job 检查统一版本，将主包和五个平台子包保存到 `npm-package` artifact，随后先在 npmjs.com 发布平台子包，再发布主包。各包仓库可以分别重试。

发布步骤直接依赖 Release Please 的输出，不依赖 GITHUB_TOKEN 创建标签后再次触发工作流。

基础编译与统一版本检查通过后才运行 Release Please；npm 发布同时依赖基础检查和五个平台构建成功。`skip-core` 仅在填写已有标签、手动重试时生效，正常新版本始终先发布 core。

Rust SDK、Node.js 和 Python 绑定共用版本号，统一版本由 `VERSION` 指定，由根目录 `.release-please-config.json` 和 `.release-please-manifest.json` 管理，保留现有 `qqbot-sdk-rs-vX.Y.Z` 标签格式。Rust 或 Node.js 的变更都进入同一个版本 PR。

根目录是 Cargo workspace，成员为 `packages/core`、`packages/rust`、`packages/npm` 和 `packages/python`。根目录 `VERSION` 是统一版本源。Release Please 使用 simple 策略更新 `VERSION`，通过 `extra-files` 同步四个 crate 的版本、本地 core 依赖版本、根目录唯一的 `Cargo.lock`、npm `package.json` 与 npm lockfile。Rust 入口和 napi-rs 绑定都依赖共享 core，绑定 crate 不单独发布到 crates.io。CI 的 `npm run check:versions` 会检查所有版本和锁文件，发现偏差立即失败。根目录 CHANGELOG 是统一发版记录。

修改依赖后，运行 `cargo check --manifest-path packages/npm/Cargo.toml` 并提交必要的锁文件更新；发布使用 `--locked` 构建。正常发版不手动执行 `npm version`。

## 支持的平台 📦

| 平台         | 架构                | 二进制文件                       |
| ------------ | ------------------- | -------------------------------- |
| Windows MSVC | x64                 | `qqbot-sdk.win32-x64-msvc.node`  |
| Linux glibc  | x64                 | `qqbot-sdk.linux-x64-gnu.node`   |
| Linux glibc  | arm64               | `qqbot-sdk.linux-arm64-gnu.node` |
| macOS        | Intel x64           | `qqbot-sdk.darwin-x64.node`      |
| macOS        | Apple Silicon arm64 | `qqbot-sdk.darwin-arm64.node`    |

主包通过 `optionalDependencies` 引用同版本的平台子包，例如 `qqbot-sdk-js-win32-x64-msvc`。npm 根据 `os`、`cpu` 和 Linux 的 `libc` 选择平台子包，每个子包包含一份原生二进制。安装时使用默认的可选依赖设置即可，无需 Rust。Linux x64 使用 Ubuntu 22.04，arm64 使用 Ubuntu 24.04 构建，运行环境需要对应或更新的 glibc。当前支持范围见上表。

## 首次配置 📦

### GitHub 📦

在仓库 Settings → Actions → General 中允许 GitHub Actions 创建和批准 Pull Request。工作流仅在 `main` 上运行 Release Please 和发布步骤，PR 运行 Rust 检查及多平台构建。Rust 发布需要有两个 crate 发布权限的仓库 Secret `CRATES_API_TOKEN`。

仓库地址默认使用 `Lovely-02/qqbot-sdk-rs`。如果迁移仓库，同时修改 `packages/npm/package.json` 中的 repository、homepage 和 bugs。

### npmjs.com 📦

主包和五个平台子包均通过 `https://registry.npmjs.org` 公开发布。工作流通过 GitHub Actions OIDC 认证并附带 provenance。

首发可在 Actions 的 `npm-package` artifact 下载六个 tarball，用有发布权限的 npm 账号执行 `npm login --registry=https://registry.npmjs.org`。逐一执行 `npm publish <tarball> --access=public --registry=https://registry.npmjs.org` 并完成双重验证，先发五个平台包，最后发主包。artifact 在自动发布步骤前上传，即使该步骤认证失败也可下载。

首次发布后，在 npmjs.com 为六个包分别配置 GitHub Actions Trusted Publisher。Organization or user 填 `Lovely-02`，Repository 填 `qqbot-sdk-rs`，Workflow filename 填 `release.yml`，允许 `npm publish`。Environment name 留空，并在配置后的两天内通过工作流发布新版本以验证关联。[npm Trusted Publishing 文档](https://docs.npmjs.com/trusted-publishers/)

在已通过检查的提交上创建并推送 `npm-vX.Y.Z` 标签，可以只构建、发布当前统一版本的 npm 包，不会发布 Cargo 包。标签版本必须与 VERSION 一致；后续正常统一发版仍由 Release Please 触发。

公开包的安装命令为 `npm install qqbot-sdk-js`。

## 日常操作 📦

本地验证（在仓库根目录执行）：

```powershell
cd packages/npm
npm ci
npm run build
npm run typecheck
npm pack --dry-run
```

`npm run build` 编译本机原生模块和 TypeScript 封装，并生成声明文件。`npm run typecheck` 检查源码、示例和发布脚本。普通 `npm pack` 用于本地验证，包含当前已构建的原生文件。对外发布使用下文生成的发行包。

五个平台产物汇总后，使用 `npm run pack:release` 在 `release-packages/` 生成六个发行包。脚本编译 TypeScript，校验原生文件和发布标签，并从主包版本生成所有平台子包的版本和依赖声明。发布前运行 `check:versions` 校验 Rust、npm、manifest 和锁文件。

正常发布只需合并统一版本 PR，不手动执行 `npm version` 或单独修改 manifest。不要把打包产物、原生二进制或凭据提交到仓库。

## 失败后重试 📦

如果发布步骤失败且目标仓库尚未发布该版本：GitHub Actions → 🚀 统一发布 → Run workflow，选择 `main`，在 `tag` 中填写已有的统一发布标签，例如 `qqbot-sdk-rs-vX.Y.Z`。`target` 选择 `npm` 只重试 npm、`rust` 只重试 crates.io、`both` 重试 crates.io 和 npmjs.com，`python` 只重试 PyPI，`all` 重试三个仓库。工作流会从该标签重新构建并发布，不会创建新版本 PR。已在某一仓库发布成功的版本不必重试该仓库。首次发布 `qqbot-sdk-js` 时，使用包含新包名的提交创建 `npm-vX.Y.Z` 标签。

- Rust core 已发布而 Rust 入口失败：手动重试时选择 `target=rust`，勾选 `skip-core`，继续发布 Rust 入口；正常发版保持该选项关闭。
- 平台子包部分发布成功：重试会跳过已发布的同版本子包，发布剩余子包后再发布主包。如果主包已发布，有代码变更时需要发布新版本。
- 身份或权限错误：检查 npm 账号对相关包的发布权限和各包的 Trusted Publisher 配置。
- 构建失败：修复源码或构建配置并发布新版本；手动重试仍使用标签处的源码，不能包含标签之后的修复。
- 缺少二进制：检查五个平台的 build job 和 `native-*` artifacts；只有全部成功后才进入发布步骤。

npm 的设置和实际发布需要在账号/远端完成；新增这些配置文件本身不会立即发布包。

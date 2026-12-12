# 🌸 QQBot SDK 开发手册

[📖 打开在线手册](https://lovely-02.github.io/qqbot-sdk-rs/) · [🦀 Rust](https://lovely-02.github.io/qqbot-sdk-rs/rust/) · [🍡 Node.js](https://lovely-02.github.io/qqbot-sdk-rs/node/) · [🐍 Python](https://lovely-02.github.io/qqbot-sdk-rs/python/)

这里是 [qqbot-sdk-rs](https://github.com/Lovely-02/qqbot-sdk-rs) 的 `docs` 分支。文档面向 0.6 系列，使用 VitePress 构建。想让小助手回复第一条消息，可以直接跟着 [`/ping` 实战](https://lovely-02.github.io/qqbot-sdk-rs/guide/projects.html) 运行。

## 📝 修改文档

| 想改什么 | 文件位置 |
| --- | --- |
| 接入、配置和排错 | `docs/guide/` |
| 各端独立的安装与示例 | `docs/rust/`、`docs/node/`、`docs/python/` |
| 事件场景、接口细节、对照表 | `docs/events/`、`docs/api/`、`docs/reference/` |
| 网站入口、导航和主题 | `docs/index.md`、`docs/.vitepress/config.mts`、`docs/.vitepress/theme/` |

站内 Markdown 链接用 `/guide/console` 这样的站点路径。包说明和外部页面用 [完整地址](https://lovely-02.github.io/qqbot-sdk-rs/guide/console.html)，普通页面以 `.html` 结尾，目录首页保留末尾的 `/`。调整标题时请保留已经发布的锚点。

## 🍵 本地预览

使用 Node.js 22 或更高版本，在本分支根目录运行

```sh
npm ci
npm run docs:dev
```

预览生产构建时，依次运行 `npm run docs:build` 和 `npm run docs:preview`。在终端给出的地址打开 `/qqbot-sdk-rs/`，检查页面、代码示例和跳转。

## 🚀 发布

推送到 `docs` 分支会触发 [部署工作流](.github/workflows/deploy.yml)，将 `docs/.vitepress/dist` 发布到 GitHub Pages。仓库 Pages 的来源应选择 GitHub Actions，部署环境为 `github-pages`。构建目录由 Git 忽略。

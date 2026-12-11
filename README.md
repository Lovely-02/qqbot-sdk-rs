# 🌸 qqbot-sdk-rs 文档

中文 VitePress 文档，适用于 qqbot-sdk-rs 0.6 系列。

- [浏览文档站](https://lovely-02.github.io/qqbot-sdk-rs/)
- [SDK 源码与发行记录](https://github.com/Lovely-02/qqbot-sdk-rs)

## 本地开发

使用 Node.js 22 或更新版本。

~~~sh
npm ci
npm run docs:dev
~~~

执行 `npm run docs:build` 构建站点，再执行 `npm run docs:preview` 预览。站点路径为 `/qqbot-sdk-rs/`，构建产物在 `docs/.vitepress/dist`。

## 发布

推送到 `docs` 分支会触发 GitHub Actions，将构建产物部署到 GitHub Pages。仓库 Pages 的发布来源应为 GitHub Actions，部署环境为 `github-pages`。

import { defineConfig } from 'vitepress'

const repository = 'https://github.com/Lovely-02/qqbot-sdk-rs'
const platforms = [
  { id: 'rust', text: '🦀 Rust · Cargo' },
  { id: 'node', text: '🍡 Node.js · npm' },
  { id: 'python', text: '🐍 Python · PyPI' },
]

const intro = [
  { text: '接入准备', link: '/guide/' },
  { text: '开放平台与测试', link: '/guide/console' },
  { text: '三端 /ping 实战', link: '/guide/projects' },
]
const setup = [
  { text: '配置与连接', link: '/guide/configuration' },
  { text: 'Webhook 回调', link: '/guide/webhook' },
  { text: '群聊与频道管理', link: '/guide/management' },
  { text: '运行与排错', link: '/guide/operations' },
  { text: '从 0.6.2 迁移', link: '/guide/migration' },
]
const guides = { text: '🌱 开发指南', items: [...intro, ...setup] }

const apiIndex = { text: 'HTTP API 对照', link: '/reference/api' }
const eventIndex = { text: '事件与订阅名', link: '/reference/events' }
const segmentIndex = { text: '消息段速查', link: '/reference/segments' }
const bindings = { text: 'Node.js 与 Python 进阶', link: '/reference/bindings' }
const reference = { text: '📚 快速查阅', items: [apiIndex, eventIndex, segmentIndex, bindings] }

const messageGuides = {
  text: '💬 消息与媒体',
  items: [
    { text: '文本、提及与引用', link: '/guide/message-format' },
    { text: '富文本与按钮', link: '/guide/message-controls' },
    { text: '富媒体上传与发送', link: '/guide/media' },
  ],
}

const eventGuides = {
  text: '🔔 事件专题',
  items: [
    { text: '群聊消息与权限', link: '/events/group' },
    { text: '好友单聊', link: '/events/single' },
    { text: '频道消息', link: '/events/channel' },
    { text: '频道私信', link: '/events/direct' },
    { text: '按钮与指令互动', link: '/events/interaction' },
  ],
}

const apiGroups = {
  text: '🗂️ API 分组',
  items: [
    { text: '机器人资料与网关', link: '/api/bot' },
    { text: '好友资料与流式消息', link: '/api/users' },
    { text: '群聊与成员管理', link: '/api/groups' },
    { text: '频道、角色与成员', link: '/api/guilds' },
    { text: '子频道内容与权限', link: '/api/channels' },
    { text: '消息发送、撤回与上传', link: '/api/messages' },
    { text: '按钮与指令互动接口', link: '/api/interactions' },
    { text: 'Markdown 图片素材', link: '/api/materials' },
    { text: '机器人菜单', link: '/api/menu' },
    { text: '指令面板与目标', link: '/api/panels' },
    { text: '运营链接工具', link: '/api/utility' },
    { text: '访问凭证与缓存', link: '/api/auth' },
  ],
}

const platformLinks = {
  text: '🌸 SDK 快速上手',
  items: platforms.map(({ id, text }) => ({ text, link: `/${id}/` })),
}

const platformSidebars = Object.fromEntries(
  platforms.map(({ id, text }) => [
    `/${id}/`,
    [
      {
        text,
        items: [
          { text: '安装与快速上手', link: `/${id}/` },
          { text: '/ping 实战', link: `/${id}/project` },
          { text: '消息与富媒体', link: `/${id}/messages` },
          { text: '事件与网关', link: `/${id}/events` },
        ],
      },
      guides,
      reference,
    ],
  ]),
)

export default defineConfig({
  lang: 'zh-CN',
  title: 'QQBot SDK',
  description: 'QQ 机器人 SDK 的中文文档，支持 Rust、Node.js 与 Python。',
  base: '/qqbot-sdk-rs/',
  lastUpdated: true,
  head: [
    ['link', { rel: 'icon', href: '/qqbot-sdk-rs/favicon.png' }],
    ['meta', { property: 'og:image', content: 'https://lovely-02.github.io/qqbot-sdk-rs/mascot.webp' }],
  ],
  themeConfig: {
    logo: { src: '/favicon.png', alt: '' },
    notFound: {
      title: '这封信走丢啦',
      quote: '试试搜索文档，或回到首页重新选一条路线吧。🌸',
      linkText: '回到首页',
      linkLabel: '回到 QQBot SDK 首页',
    },
    nav: [
      {
        text: '快速开始',
        activeMatch: '^/(guide/(?:$|console|projects)|(rust|node|python)/)',
        items: [...intro, ...platformLinks.items],
      },
      {
        text: '开发指南',
        activeMatch: '^/guide/(configuration|webhook|management|operations|migration|media|message-)|^/reference/(segments|bindings)',
        items: [
          { text: '连接与运行', items: setup },
          { ...messageGuides, items: [segmentIndex, ...messageGuides.items] },
          { text: '进阶', items: [bindings] },
        ],
      },
      {
        text: '事件',
        activeMatch: '^/(events/|reference/events)',
        items: [eventIndex, ...eventGuides.items],
      },
      { text: 'API 参考', link: '/reference/api', activeMatch: '^/(api/|reference/api)' },
      { text: '版本记录', link: `${repository}/releases` },
    ],
    sidebar: {
      ...platformSidebars,
      '/guide/': [guides, messageGuides, platformLinks, reference],
      '/reference/': [
        reference,
        { ...apiGroups, collapsed: true },
        { ...eventGuides, collapsed: true },
        { ...messageGuides, collapsed: true },
      ],
      '/api/': [{ ...apiGroups, items: [apiIndex, ...apiGroups.items] }, messageGuides, eventGuides],
      '/events/': [
        { ...eventGuides, items: [eventIndex, ...eventGuides.items] },
        {
          text: '🔌 事件接入',
          items: [
            { text: '开放平台与测试', link: '/guide/console' },
            { text: 'Webhook 回调', link: '/guide/webhook' },
            ...platforms.map(({ id, text }) => ({ text, link: `/${id}/events` })),
          ],
        },
      ],
    },
    socialLinks: [{ icon: 'github', link: repository }],
    search: {
      provider: 'local',
      options: {
        locales: {
          root: {
            translations: {
              button: { buttonText: '搜索文档', buttonAriaLabel: '搜索文档' },
              modal: {
                displayDetails: '显示详细结果',
                resetButtonTitle: '清除搜索',
                backButtonTitle: '返回',
                noResultsText: '未找到相关结果',
                footer: {
                  selectText: '选择',
                  navigateText: '切换',
                  closeText: '关闭',
                },
              },
            },
          },
        },
      },
    },
    outline: { level: [2, 3], label: '本页目录' },
    docFooter: { prev: '上一页', next: '下一页' },
    editLink: { pattern: `${repository}/edit/docs/docs/:path`, text: '在 GitHub 上编辑此页' },
    lastUpdated: { text: '最近更新' },
    sidebarMenuLabel: '目录',
    returnToTopLabel: '回到顶部',
    darkModeSwitchLabel: '切换配色',
    lightModeSwitchTitle: '切换到浅色模式',
    darkModeSwitchTitle: '切换到深色模式',
    footer: {
      message: `QQBot SDK · <a href="${repository}/blob/main/LICENSE">MIT License</a>`,
      copyright: 'Made with 🌸 by Lovely-02',
    },
  },
})

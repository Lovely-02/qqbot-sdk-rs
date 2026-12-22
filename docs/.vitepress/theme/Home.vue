<script setup lang="ts">
import { withBase } from 'vitepress'
import InstallCommand from './InstallCommand.vue'

const languages = [
  { id: 'rust', name: 'Rust', icon: '🦀', runtime: 'Cargo · Rust 1.88+', command: 'cargo add qqbot-sdk-rs' },
  { id: 'node', name: 'Node.js', icon: '🍡', runtime: 'npm · Node.js 22+', command: 'npm i qqbot-sdk-js@latest' },
  { id: 'python', name: 'Python', icon: '🐍', runtime: 'PyPI · Python 3.10+', command: 'pip install -U qqbot-sdk-python' },
]

const topics = [
  ['💬', '消息与回复', '提及、引用、Markdown 和按钮', 'reference/segments'],
  ['🔔', '事件订阅', '事件名、主题与 Intents 对照', 'reference/events'],
  ['🖼️', '富媒体', '上传图片、音视频和文件', 'guide/media'],
  ['🔌', '接入配置', '选择 WebSocket 或 Webhook', 'guide/configuration'],
  ['🎮', '群聊与频道', '管理成员、角色和权限', 'guide/management'],
  ['🧰', '运行与排错', '检查日志、错误码和限频', 'guide/operations'],
]
</script>

<template>
  <main class="home">
    <div class="wrap">
      <section class="hero" aria-labelledby="home-title">
        <div class="intro">
          <h1 id="home-title">QQBot <span>SDK</span></h1>
          <p class="subtitle">QQ 机器人开发手册</p>
          <p class="lead">用 Rust、Node.js 或 Python，让你的小助手发出第一条消息。</p>
          <div class="actions">
            <a class="primary" :href="withBase('/guide/')">快速开始 <i class="arrow" aria-hidden="true"></i></a>
            <a :href="withBase('/reference/api.html')">
              <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 6c-3-2-6-2-10-1v14c4-1 7-1 10 1 3-2 6-2 10-1V5c-4-1-7-1-10 1Zm0 0v14" />
              </svg>
              API 速查
            </a>
          </div>
        </div>
        <div class="art" aria-hidden="true">
          <svg viewBox="0 0 520 390" class="orbit" fill="none">
            <ellipse cx="262" cy="209" rx="239" ry="113" transform="rotate(-23 262 209)" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-dasharray="4 8" />
            <path fill="#ffc668" d="M76 184Q80 202 94 204Q80 207 76 225Q73 207 58 204Q73 202 76 184M440 37Q442 50 453 52Q442 54 440 67Q438 54 427 52Q438 50 440 37" />
            <path fill="#eb96bd" d="M417 326c-17-14-25-19-19-27 5-6 12-5 16 2 4-9 14-9 17-3q5 8-14 28Z" />
          </svg>
          <img :src="withBase('/mascot.webp')" alt="" width="768" height="768" fetchpriority="high">
          <span class="ping">/ping</span>
          <span class="pong">pong! <b>♥</b></span>
        </div>
      </section>

      <section aria-labelledby="languages">
        <div class="heading">
          <h2 id="languages"><span aria-hidden="true">🌸</span> 选择开发语言</h2>
          <a :href="withBase('/guide/projects.html')">写一个 /ping 机器人 <i class="arrow" aria-hidden="true"></i></a>
        </div>
        <div class="grid">
          <div v-for="lang in languages" :key="lang.id" :class="['language', lang.id]">
            <a :href="withBase('/' + lang.id + '/')">
              <span class="sticker" aria-hidden="true">{{ lang.icon }}</span>
              <div>
                <h3>{{ lang.name }}</h3>
                <p>{{ lang.runtime }}</p>
              </div>
              <i class="arrow" aria-hidden="true"></i>
            </a>
            <InstallCommand :command="lang.command" />
          </div>
        </div>
      </section>

      <section class="topics" aria-labelledby="topics">
        <div class="heading"><h2 id="topics"><span aria-hidden="true">📚</span> 常用文档</h2></div>
        <div class="grid">
          <a v-for="[icon, name, summary, path] in topics" :key="path" :href="withBase('/' + path + '.html')">
            <span aria-hidden="true">{{ icon }}</span>
            <div><h3>{{ name }}</h3><p>{{ summary }}</p></div>
          </a>
        </div>
      </section>
    </div>
  </main>
</template>

<style scoped src="./home.css"></style>

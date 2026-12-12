<script setup lang="ts">
import { onUnmounted, ref } from 'vue'

const props = defineProps<{ command: string }>()
const code = ref<HTMLElement>()
const feedback = ref('')
let timer: ReturnType<typeof setTimeout>

async function copy() {
  try {
    await navigator.clipboard.writeText(props.command)
    feedback.value = '已复制'
  } catch {
    if (code.value) window.getSelection()?.selectAllChildren(code.value)
    feedback.value = '请手动复制'
  }
  clearTimeout(timer)
  timer = setTimeout(() => { feedback.value = '' }, 2200)
}

onUnmounted(() => clearTimeout(timer))
</script>

<template>
  <div class="install">
    <code ref="code">{{ command }}</code>
    <button type="button" :aria-label="'复制命令 ' + command" title="复制安装命令" @click="copy">
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
        <rect x="8" y="8" width="12" height="13" rx="3" />
        <path d="M5 16a2 2 0 0 1-2-2V6a3 3 0 0 1 3-3h8a2 2 0 0 1 2 2" />
      </svg>
    </button>
    <span role="status">{{ feedback }}</span>
  </div>
</template>

<style scoped>
.install {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  border-radius: 11px;
  padding-left: 14px;
  background: var(--tint);
  color: var(--vp-c-text-1);
}
code { overflow-wrap: anywhere; font-size: 13px; user-select: all; }
button { display: grid; place-items: center; flex: 0 0 44px; height: 44px; color: var(--vp-c-text-2); }
button:hover { color: var(--accent); }
span:not(:empty) {
  position: absolute;
  bottom: 96%;
  right: 0;
  border-radius: 8px;
  padding: 3px 10px;
  background: var(--vp-c-text-1);
  color: var(--vp-c-bg);
  font-size: 13px;
}
</style>

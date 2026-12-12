<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'

defineProps<{ label: string; placeholder: string }>()
const content = ref<HTMLElement>()
const query = ref('')
const count = ref(0)
const total = ref(0)

// 索引仍由 Markdown 生成。只在挂载后建立一次行索引，保留静态站点的表格和深链接。
const normalize = (s: string) => s.toLowerCase().replace(/[\s._-]/g, '')
const groups: {
  nodes: HTMLElement[]
  rows: { element: HTMLTableRowElement; text: string }[]
}[] = []

onMounted(() => {
  let nodes: HTMLElement[] = []
  for (const element of content.value!.children) {
    nodes.push(element as HTMLElement)
    if (!(element instanceof HTMLTableElement)) continue
    const group = nodes.find(node => node.tagName === 'H3')?.textContent ?? ''
    const rows = Array.from(element.querySelectorAll('tbody tr'), row => ({
      element: row as HTMLTableRowElement,
      text: normalize(group + ' ' + row.textContent),
    }))
    groups.push({ nodes, rows })
    total.value += rows.length
    nodes = []
  }
  count.value = total.value
  window.addEventListener('hashchange', clear)
})

onUnmounted(() => window.removeEventListener('hashchange', clear))

function filter(value: string) {
  query.value = value
  const keyword = normalize(value)
  count.value = 0
  for (const { nodes, rows } of groups) {
    let matches = 0
    for (const { element, text } of rows) {
      element.hidden = !text.includes(keyword)
      if (!element.hidden) matches++
    }
    for (const node of nodes) node.hidden = !matches
    count.value += matches
  }
}

function clear() {
  if (query.value) filter('')
}
</script>

<template>
  <div v-if="total" class="filter" role="search" :aria-label="label">
    <input
      type="search" :aria-label="label" :placeholder="placeholder" :value="query"
      @input="filter(($event.target as HTMLInputElement).value)" @keydown.esc="clear"
    >
    <span role="status">{{ count ? count + ' / ' + total : '没找到，换个词试试' }}</span>
  </div>
  <div ref="content" class="results"><slot /></div>
</template>

<style scoped>
.filter { display: flex; align-items: center; flex-wrap: wrap; gap: 8px 12px; margin: 20px 0; }
input {
  flex: 1 1 220px;
  min-width: 0;
  padding: 9px 14px;
  font-size: 16px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 12px;
  background: var(--vp-c-bg-soft);
}
input:focus-visible { outline: 2px solid var(--vp-c-brand-1); outline-offset: 2px; }
span { color: var(--vp-c-text-2); font-size: 14px; font-variant-numeric: tabular-nums; }
.results :deep([hidden]) { display: none; }
</style>

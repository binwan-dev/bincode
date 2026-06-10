<script setup lang="ts">
import type { FileChange } from '@/types'
import { computed } from 'vue'

const props = defineProps<{ file: FileChange }>()

const statusLabel = computed(() => {
  const map: Record<string, string> = { added: 'A', modified: 'M', removed: 'D' }
  return map[props.file.status] ?? '?'
})

const statusClass = computed(() => `status-${props.file.status}`)

const lines = computed(() => {
  return props.file.diff.split('\n').map((line, i) => {
    let cls = ''
    if (line.startsWith('+')) cls = 'added'
    else if (line.startsWith('-')) cls = 'removed'
    else if (line.startsWith('@@')) cls = 'hunk'
    return { text: line, cls, key: i }
  })
})
</script>

<template>
  <div class="diff-container">
    <div class="diff-header">
      <span class="diff-status" :class="statusClass">{{ statusLabel }}</span>
      <span class="diff-path">{{ file.path }}</span>
      <span class="diff-lang">{{ file.language }}</span>
    </div>
    <div class="diff-content">
      <div
        v-for="line in lines"
        :key="line.key"
        class="diff-line"
        :class="line.cls"
      >
        <span class="line-num">{{ line.key + 1 }}</span>
        <span class="line-text">{{ line.text }}</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.diff-container {
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  overflow: hidden;
}
.diff-header {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 7px 12px;
  background: var(--bg-elevated);
  border-bottom: 1px solid var(--border-subtle);
  font-size: 11px;
}
.diff-status {
  font-weight: 700;
  letter-spacing: 0.5px;
}
.diff-status.status-added { color: var(--diff-added-text); }
.diff-status.status-modified { color: var(--warn); }
.diff-status.status-removed { color: var(--diff-removed-text); }
.diff-path {
  flex: 1;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.diff-lang {
  color: var(--text-dim);
}
.diff-content {
  overflow-x: auto;
  font-size: 12px;
  line-height: 1.55;
}
.diff-line {
  display: flex;
  min-height: 22px;
}
.diff-line.added {
  background: var(--diff-added);
}
.diff-line.removed {
  background: var(--diff-removed);
}
.diff-line.hunk {
  background: rgba(100, 181, 246, 0.06);
}
.line-num {
  flex-shrink: 0;
  width: 40px;
  text-align: right;
  padding: 0 8px;
  color: var(--text-dim);
  user-select: none;
  border-right: 1px solid var(--border-subtle);
}
.line-text {
  padding: 0 12px;
  white-space: pre;
  color: var(--text-primary);
}
.diff-line.added .line-text { color: var(--diff-added-text); }
.diff-line.removed .line-text { color: var(--diff-removed-text); }
.diff-line.hunk .line-text { color: var(--info); }
</style>

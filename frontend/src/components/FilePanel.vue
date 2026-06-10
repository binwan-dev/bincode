<script setup lang="ts">
import type { FileChange } from '@/types'
import FileDiff from './FileDiff.vue'
import { ref } from 'vue'

defineProps<{
  files: FileChange[]
  visible: boolean
  activeFile: string | null
}>()

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'select-file', path: string): void
}>()

const expanded = ref<Record<string, boolean>>({})

function toggleExpand(path: string) {
  expanded.value[path] = !expanded.value[path]
}

function isExpanded(path: string) {
  return expanded.value[path] ?? true
}
</script>

<template>
  <aside class="file-panel" :class="{ hidden: !visible }">
    <div class="panel-header">
      <span class="panel-title">FILES</span>
      <button class="close-btn" @click="emit('close')">✕</button>
    </div>

    <div v-if="files.length === 0" class="panel-empty">
      <p>暂无修改文件</p>
    </div>

    <div class="file-list">
      <div
        v-for="file in files"
        :key="file.path"
        class="file-item"
        :class="{ active: file.path === activeFile }"
      >
        <div
          class="file-item-header"
          @click="emit('select-file', file.path); toggleExpand(file.path)"
        >
          <span class="file-status" :class="`status-${file.status}`">
            {{ file.status === 'added' ? 'A' : file.status === 'modified' ? 'M' : 'D' }}
          </span>
          <span class="file-path">{{ file.path }}</span>
          <span class="expand-icon">{{ isExpanded(file.path) ? '▾' : '▸' }}</span>
        </div>
        <div v-show="isExpanded(file.path)" class="file-diff-wrapper">
          <FileDiff :file="file" />
        </div>
      </div>
    </div>
  </aside>
</template>

<style scoped>
.file-panel {
  width: 440px;
  height: 100%;
  display: flex;
  flex-direction: column;
  border-left: 1px solid var(--border-subtle);
  background: var(--bg-surface);
  transition: width 0.2s ease, opacity 0.2s ease;
  overflow: hidden;
}
.file-panel.hidden {
  width: 0;
  opacity: 0;
  border-left: none;
}

.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-md) var(--space-lg);
  border-bottom: 1px solid var(--border-subtle);
  flex-shrink: 0;
}
.panel-title {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 1.5px;
  color: var(--text-dim);
}
.close-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 26px;
  height: 26px;
  border: none;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  font-size: 13px;
}
.close-btn:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.panel-empty {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 12px;
  color: var(--text-dim);
}

.file-list {
  flex: 1;
  overflow-y: auto;
  padding: var(--space-sm);
  display: flex;
  flex-direction: column;
  gap: var(--space-sm);
}

.file-item {
  border: 1px solid transparent;
  border-radius: var(--radius-md);
  overflow: hidden;
  transition: border-color 0.12s;
}
.file-item.active {
  border-color: var(--border-active);
}
.file-item-header {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 10px;
  cursor: pointer;
  user-select: none;
  transition: background 0.12s;
  border-radius: var(--radius-md);
}
.file-item-header:hover {
  background: var(--bg-hover);
}
.file-status {
  font-size: 10px;
  font-weight: 700;
  width: 18px;
  height: 18px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 3px;
  flex-shrink: 0;
}
.file-status.status-added { color: var(--diff-added-text); background: var(--diff-added); }
.file-status.status-modified { color: var(--warn); background: rgba(255, 171, 64, 0.12); }
.file-status.status-removed { color: var(--diff-removed-text); background: var(--diff-removed); }
.file-path {
  flex: 1;
  font-size: 12px;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.expand-icon {
  color: var(--text-dim);
  font-size: 11px;
  flex-shrink: 0;
}

.file-diff-wrapper {
  padding: 0 0 var(--space-sm);
}
</style>

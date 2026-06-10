<script setup lang="ts">
import { ref } from 'vue'

defineProps<{
  showFiles: boolean
}>()

defineEmits<{
  (e: 'toggle-files'): void
}>()
</script>

<template>
  <div class="app-shell">
    <div class="main-area">
      <div class="top-bar">
        <span class="logo">▚ bincode</span>
        <div class="top-actions">
          <button class="top-btn" :class="{ active: showFiles }" @click="$emit('toggle-files')">
            <svg width="14" height="14" viewBox="0 0 14 14" fill="none"><rect x="1" y="2" width="12" height="10" rx="1" stroke="currentColor" stroke-width="1.2"/><line x1="4" y1="1" x2="4" y2="3" stroke="currentColor" stroke-width="1"/><line x1="10" y1="1" x2="10" y2="3" stroke="currentColor" stroke-width="1"/></svg>
            <span v-if="showFiles" class="dot" />
          </button>
        </div>
      </div>
      <div class="workspace">
        <slot name="chat" />
        <slot name="files" />
      </div>
    </div>
  </div>
</template>

<style scoped>
.app-shell {
  height: 100%;
  display: flex;
  flex-direction: column;
  background: var(--bg-root);
}

.main-area {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.top-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 40px;
  padding: 0 var(--space-lg);
  border-bottom: 1px solid var(--border-subtle);
  background: var(--bg-surface);
  flex-shrink: 0;
  user-select: none;
}
.logo {
  font-size: 13px;
  font-weight: 700;
  color: var(--text-primary);
  letter-spacing: 0.5px;
}
.top-actions {
  display: flex;
  gap: 4px;
}
.top-btn {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border: none;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  transition: all 0.12s;
}
.top-btn:hover { background: var(--bg-hover); color: var(--text-primary); }
.top-btn.active { color: var(--accent); }
.dot {
  position: absolute;
  top: 6px;
  right: 6px;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--accent);
}

.workspace {
  flex: 1;
  display: flex;
  min-height: 0;
}
</style>

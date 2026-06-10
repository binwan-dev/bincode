<script setup lang="ts">
import { ref, computed } from 'vue'
import type { MessageSegment, CodeSegment } from '@/types'
import StreamingText from './StreamingText.vue'

const props = defineProps<{
  segments: MessageSegment[]
  streaming?: boolean
  streamingText?: string
}>()

const emit = defineEmits<{
  (e: 'button', action: string): void
  (e: 'open-file', path: string): void
}>()

const collapsed = ref<Record<number, boolean>>({})

const isError = computed(() => {
  const first = props.segments[0]
  return first?.type === 'text' && first.content.startsWith('请求失败')
})

function toggleCollapse(idx: number, defaultOpen?: boolean) {
  if (collapsed.value[idx] === undefined) {
    collapsed.value[idx] = !defaultOpen
  } else {
    collapsed.value[idx] = !collapsed.value[idx]
  }
}

function isCollapsed(idx: number, defaultOpen?: boolean): boolean {
  return collapsed.value[idx] ?? !defaultOpen
}

function codeLines(seg: CodeSegment): string[] {
  return seg.content.split('\n')
}
</script>

<template>
  <div class="bubble" :class="{ error: isError }">
    <div v-for="(seg, i) in segments" :key="i" class="segment">
      <template v-if="seg.type === 'text'">
        <p class="text-block" :class="{ 'text-error': isError }">{{ seg.content }}</p>
      </template>

      <template v-else-if="seg.type === 'code'">
        <div class="code-block">
          <div class="code-header">
            <span class="code-lang">{{ seg.language }}</span>
            <span v-if="seg.fileName" class="code-file">{{ seg.fileName }}</span>
          </div>
          <pre><code>{{ seg.content }}</code></pre>
        </div>
      </template>

      <template v-else-if="seg.type === 'image'">
        <div class="image-block">
          <img :src="seg.src" :alt="seg.alt" loading="lazy" />
          <span class="image-alt">{{ seg.alt }}</span>
        </div>
      </template>

      <template v-else-if="seg.type === 'button'">
        <button
          class="action-btn"
          :class="seg.variant"
          @click="emit('button', seg.action)"
        >
          {{ seg.label }}
        </button>
      </template>

      <template v-else-if="seg.type === 'collapsible'">
        <div class="collapsible" :class="{ open: !isCollapsed(i, seg.defaultOpen) }">
          <div class="collapsible-header" @click="toggleCollapse(i, seg.defaultOpen)">
            <span class="toggle-icon">{{ isCollapsed(i, seg.defaultOpen) ? '▸' : '▾' }}</span>
            <span class="collapsible-title">{{ seg.title }}</span>
          </div>
          <div v-show="!isCollapsed(i, seg.defaultOpen)" class="collapsible-body">
            <p>{{ seg.content }}</p>
          </div>
        </div>
      </template>

      <template v-else-if="seg.type === 'doc_ref'">
        <div class="doc-ref" @click="emit('open-file', seg.path)">
          <span class="doc-icon">📄</span>
          <div class="doc-info">
            <span class="doc-path">{{ seg.path }}</span>
            <span class="doc-snippet">{{ seg.snippet }}</span>
          </div>
        </div>
      </template>
    </div>

    <div v-if="streaming && !streamingText && segments.length === 0" class="thinking-block">
      <span class="thinking-dot" />
      <span class="thinking-label">思考中</span>
    </div>

    <div v-if="streaming && streamingText" class="streaming-block">
      <StreamingText :text="streamingText" :speed="16" />
    </div>
  </div>
</template>

<style scoped>
.bubble {
  display: flex;
  flex-direction: column;
  gap: var(--space-md);
}

.segment {
  display: contents;
}

.text-block {
  line-height: 1.65;
  color: var(--text-primary);
}
.text-error {
  color: var(--error);
}

.code-block {
  background: #0d1117;
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  overflow: hidden;
}
.code-header {
  display: flex;
  justify-content: space-between;
  padding: 6px 12px;
  background: var(--bg-elevated);
  border-bottom: 1px solid var(--border-subtle);
  font-size: 11px;
  color: var(--text-secondary);
}
.code-lang {
  text-transform: uppercase;
  letter-spacing: 0.5px;
  color: var(--accent);
}
.code-file {
  color: var(--text-dim);
}
.code-block pre {
  padding: 12px;
  margin: 0;
  overflow-x: auto;
  font-size: 12px;
  line-height: 1.55;
}
.code-block code {
  font-family: var(--font-mono);
  color: var(--text-primary);
}

.image-block {
  max-width: 360px;
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  overflow: hidden;
}
.image-block img {
  width: 100%;
  display: block;
}
.image-alt {
  display: block;
  padding: 6px 10px;
  font-size: 11px;
  color: var(--text-dim);
  background: var(--bg-elevated);
}

.action-btn {
  display: inline-flex;
  align-items: center;
  padding: 7px 16px;
  border: 1px solid var(--border-active);
  border-radius: var(--radius-sm);
  background: var(--bg-elevated);
  color: var(--text-primary);
  font-family: var(--font-mono);
  font-size: 12px;
  cursor: pointer;
  transition: all 0.15s ease;
  margin-right: 8px;
}
.action-btn:hover {
  background: var(--bg-hover);
  border-color: var(--accent);
}
.action-btn.primary {
  background: var(--accent);
  border-color: var(--accent);
  color: var(--text-inverse);
}
.action-btn.primary:hover {
  box-shadow: var(--shadow-glow);
}
.action-btn.danger {
  border-color: var(--error);
  color: var(--error);
}

.collapsible {
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  overflow: hidden;
}
.collapsible.open {
  border-color: var(--border-active);
}
.collapsible-header {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  cursor: pointer;
  user-select: none;
  background: var(--bg-surface);
  transition: background 0.12s;
}
.collapsible-header:hover {
  background: var(--bg-hover);
}
.toggle-icon {
  color: var(--accent);
  font-size: 12px;
  width: 14px;
  flex-shrink: 0;
}
.collapsible-title {
  font-size: 12px;
  color: var(--text-secondary);
}
.collapsible-body {
  padding: 12px;
  border-top: 1px solid var(--border-subtle);
  background: var(--bg-elevated);
  font-size: 12px;
  color: var(--text-secondary);
}

.doc-ref {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 10px 12px;
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  background: var(--bg-surface);
  cursor: pointer;
  transition: border-color 0.12s;
}
.doc-ref:hover {
  border-color: var(--accent);
}
.doc-icon {
  font-size: 16px;
  flex-shrink: 0;
  margin-top: 1px;
}
.doc-info {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}
.doc-path {
  font-size: 12px;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.doc-snippet {
  font-size: 11px;
  color: var(--text-dim);
  line-height: 1.4;
}

.streaming-block {
  padding-top: var(--space-xs);
}

.thinking-block {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 4px 0;
}
.thinking-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--accent);
  animation: thinkPulse 1.2s ease-in-out infinite;
}
@keyframes thinkPulse {
  0%, 100% { opacity: 0.3; transform: scale(0.85); }
  50%      { opacity: 1;   transform: scale(1.15);
             box-shadow: 0 0 8px rgba(0, 230, 118, 0.6); }
}
.thinking-label {
  font-size: 12px;
  color: var(--text-dim);
}
</style>

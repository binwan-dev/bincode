<script setup lang="ts">
import { ref } from 'vue'

const props = defineProps<{ disabled?: boolean }>()

const emit = defineEmits<{
  (e: 'send', text: string): void
  (e: 'attach', kind: 'file' | 'image'): void
  (e: 'voice-start'): void
  (e: 'voice-stop'): void
}>()

const input = ref('')
const recording = ref(false)
const inputEl = ref<HTMLTextAreaElement | null>(null)

function send() {
  if (props.disabled) return
  const text = input.value.trim()
  if (!text) return
  emit('send', text)
  input.value = ''
  inputEl.value?.focus()
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Enter' && !e.shiftKey) {
    e.preventDefault()
    send()
  }
}

function toggleVoice() {
  recording.value = !recording.value
  if (recording.value) {
    emit('voice-start')
  } else {
    emit('voice-stop')
  }
}

function autoResize() {
  const el = inputEl.value
  if (!el) return
  el.style.height = 'auto'
  el.style.height = Math.min(el.scrollHeight, 140) + 'px'
}
</script>

<template>
  <div class="input-bar">
    <div class="input-actions">
      <button class="action-icon" title="附加文件" :disabled="disabled" @click="emit('attach', 'file')">
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M3 8V3a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8Zm0 0h10" stroke="currentColor" stroke-width="1.2"/></svg>
      </button>
      <button class="action-icon" title="附加图片" :disabled="disabled" @click="emit('attach', 'image')">
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><rect x="2" y="2" width="12" height="12" rx="2" stroke="currentColor" stroke-width="1.2"/><circle cx="5.5" cy="5.5" r="1.2" stroke="currentColor" stroke-width="1"/><path d="m2 12 3.5-3.5 3 3L13 8l1 5" stroke="currentColor" stroke-width="1.2"/></svg>
      </button>
    </div>

    <div class="input-wrapper">
      <textarea
        ref="inputEl"
        v-model="input"
        class="input-field"
        :class="{ muted: disabled }"
        placeholder="输入消息... (Enter 发送, Shift+Enter 换行)"
        rows="1"
        :disabled="disabled"
        @keydown="onKeydown"
        @input="autoResize"
      />
    </div>

    <div class="input-actions">
      <button
        class="action-icon"
        :class="{ active: recording }"
        title="语音输入"
        :disabled="disabled"
        @click="toggleVoice"
      >
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><rect x="6" y="1" width="4" height="8" rx="2" stroke="currentColor" stroke-width="1.2"/><path d="M3 7v1a5 5 0 0 0 10 0V7" stroke="currentColor" stroke-width="1.2"/><line x1="8" y1="11" x2="8" y2="15" stroke="currentColor" stroke-width="1.2"/></svg>
      </button>
      <button class="action-icon send-btn" :class="{ ready: input.trim() && !disabled }" :disabled="disabled" @click="send">
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M2 2l12 6L2 14l3-6-3-6z" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round"/></svg>
      </button>
    </div>
  </div>
</template>

<style scoped>
.input-bar {
  display: flex;
  align-items: flex-end;
  gap: var(--space-sm);
  padding: var(--space-md) var(--space-xl);
  border-top: 1px solid var(--border-subtle);
  background: var(--bg-surface);
}

.input-wrapper {
  flex: 1;
  min-width: 0;
}

.input-field {
  width: 100%;
  background: var(--bg-input);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  padding: 10px 14px;
  color: var(--text-primary);
  font-family: var(--font-mono);
  font-size: 13px;
  line-height: 1.5;
  resize: none;
  outline: none;
  transition: border-color 0.15s;
}
.input-field:focus {
  border-color: var(--border-active);
}
.input-field::placeholder {
  color: var(--text-dim);
}

.input-actions {
  display: flex;
  gap: 4px;
  padding-bottom: 2px;
}

.action-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 34px;
  height: 34px;
  border: none;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  transition: all 0.15s;
}
.action-icon:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}
.action-icon.active {
  background: var(--error);
  color: #fff;
}
.send-btn.ready {
  color: var(--accent);
}
.input-field.muted {
  opacity: 0.45;
  cursor: not-allowed;
}
.action-icon:disabled {
  opacity: 0.3;
  cursor: not-allowed;
}
.action-icon:disabled:hover {
  background: transparent;
  color: var(--text-secondary);
}
</style>

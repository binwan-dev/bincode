<script setup lang="ts">
import { ref, nextTick, watch, onMounted } from 'vue'
import type { ChatMessage } from '@/types'
import MessageBubble from './MessageBubble.vue'
import InputBar from './InputBar.vue'

const props = defineProps<{
  messages: ChatMessage[]
  streamingId: string | null
  streamingText: string
}>()

const emit = defineEmits<{
  (e: 'send', text: string): void
  (e: 'button', action: string): void
  (e: 'open-file', path: string): void
  (e: 'attach', kind: 'file' | 'image'): void
  (e: 'voice-start'): void
  (e: 'voice-stop'): void
}>()

const scrollEl = ref<HTMLElement | null>(null)

function scrollBottom() {
  nextTick(() => {
    if (scrollEl.value) {
      scrollEl.value.scrollTop = scrollEl.value.scrollHeight
    }
  })
}

watch(() => props.messages.length, scrollBottom)
watch(() => props.streamingText, scrollBottom)
onMounted(scrollBottom)
</script>

<template>
  <div class="chat-panel">
    <div ref="scrollEl" class="messages">
      <div v-if="messages.length === 0" class="empty-state">
        <div class="empty-icon">▚</div>
        <p class="empty-title">Bincode AI</p>
        <p class="empty-desc">输入消息或拖入文件开始对话</p>
      </div>

      <div
        v-for="msg in messages"
        :key="msg.id"
        class="message-row"
        :class="msg.role"
      >
        <span class="role-badge">{{ msg.role === 'user' ? 'YOU' : 'AI' }}</span>
        <div class="message-content">
          <MessageBubble
            :segments="msg.segments"
            :streaming="msg.id === streamingId"
            :streaming-text="msg.id === streamingId ? streamingText : undefined"
            @button="emit('button', $event)"
            @open-file="emit('open-file', $event)"
          />
        </div>
      </div>
    </div>

    <InputBar
      :disabled="streamingId !== null"
      @send="emit('send', $event)"
      @attach="emit('attach', $event)"
      @voice-start="emit('voice-start')"
      @voice-stop="emit('voice-stop')"
    />
  </div>
</template>

<style scoped>
.chat-panel {
  display: flex;
  flex-direction: column;
  flex: 1;
  height: 100%;
  min-width: 0;
}

.messages {
  flex: 1;
  overflow-y: auto;
  padding: var(--space-xl);
  display: flex;
  flex-direction: column;
  gap: var(--space-xl);
}

.empty-state {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
}
.empty-icon {
  font-size: 40px;
  color: var(--accent);
  opacity: 0.6;
}
.empty-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
}
.empty-desc {
  font-size: 12px;
  color: var(--text-dim);
}

.message-row {
  display: flex;
  gap: 12px;
  animation: fadeUp 0.25s ease;
}
.message-row.assistant {
  margin-right: auto;
}
.message-row.user {
  margin-left: auto;
  flex-direction: row-reverse;
}

@keyframes fadeUp {
  from { opacity: 0; transform: translateY(8px); }
  to   { opacity: 1; transform: translateY(0); }
}

.role-badge {
  flex-shrink: 0;
  width: 32px;
  height: 32px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 1px;
}
.message-row.assistant .role-badge {
  background: var(--accent-dim);
  color: var(--accent);
  border: 1px solid rgba(0, 230, 118, 0.25);
}
.message-row.user .role-badge {
  background: rgba(100, 181, 246, 0.12);
  color: var(--info);
  border: 1px solid rgba(100, 181, 246, 0.25);
}

.message-content {
  min-width: 0;
  padding-top: 6px;
  flex: 1;
}
</style>

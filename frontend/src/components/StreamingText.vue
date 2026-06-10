<script setup lang="ts">
import { ref, watch, onUnmounted } from 'vue'

const props = defineProps<{ text: string; speed?: number }>()
const emit = defineEmits<{ (e: 'done'): void }>()

const displayed = ref('')
const cursor = ref(true)
let idx = 0
let timer: ReturnType<typeof setInterval> | null = null
let blinkTimer: ReturnType<typeof setInterval> | null = null

function start() {
  stop()
  idx = 0
  displayed.value = ''
  const delay = props.speed ?? 18
  timer = setInterval(() => {
    if (idx < props.text.length) {
      displayed.value += props.text[idx]
      idx++
    } else {
      stop()
      cursor.value = false
      emit('done')
    }
  }, delay)
  blinkTimer = setInterval(() => { cursor.value = !cursor.value }, 530)
}

function stop() {
  if (timer) { clearInterval(timer); timer = null }
}

watch(() => props.text, start, { immediate: true })

onUnmounted(() => {
  stop()
  if (blinkTimer) clearInterval(blinkTimer)
})
</script>

<template>
  <span class="streaming-text">
    {{ displayed }}<span v-if="cursor" class="cursor">█</span>
  </span>
</template>

<style scoped>
.streaming-text {
  white-space: pre-wrap;
  word-break: break-word;
}
.cursor {
  color: var(--accent);
  animation: none;
}
</style>

<script setup lang="ts">
import { ref } from 'vue'
import type { ChatMessage } from '@/types'
import { streamChat } from '@/api'
import AppShell from '@/components/AppShell.vue'
import ChatPanel from '@/components/ChatPanel.vue'
import FilePanel from '@/components/FilePanel.vue'

const messages = ref<ChatMessage[]>([])
const files = ref<FileChange[]>([])
const showFiles = ref(false)
const activeFile = ref<string | null>(null)
const streamingId = ref<string | null>(null)
const streamingText = ref('')

interface FileChange {
  path: string
  status: 'added' | 'modified' | 'removed'
  diff: string
  language: string
}

function handleSend(text: string) {
  const uId = Date.now().toString()
  messages.value.push({
    id: uId,
    role: 'user',
    segments: [{ type: 'text', content: text }],
    timestamp: Date.now(),
  })

  const aiId = (Date.now() + 1).toString()
  const aiMsg: ChatMessage = {
    id: aiId,
    role: 'assistant',
    segments: [],
    timestamp: Date.now(),
  }
  messages.value.push(aiMsg)

  streamingId.value = aiId
  streamingText.value = ''

  ;(async () => {
    let accumulated = ''
    try {
      for await (const chunk of streamChat(text)) {
        streamingText.value += chunk
        accumulated += chunk
      }
    } catch (e) {
      const errMsg = `请求失败: ${(e as Error).message}`
      streamingText.value = errMsg
      accumulated = errMsg
    }

    const idx = messages.value.findIndex((m) => m.id === aiId)
    if (idx !== -1) {
      messages.value[idx] = {
        ...messages.value[idx],
        segments: [{ type: 'text', content: accumulated }],
      }
    }

    streamingId.value = null
    streamingText.value = ''

    // Parse files from response if any code blocks mention file paths
    parseFileChangesFromResponse(accumulated)
  })()
}

function parseFileChangesFromResponse(text: string) {
  const codeBlockRegex = /```(\w+)(?:\s+(\S+))?\n([\s\S]*?)```/g
  const changes: FileChange[] = []
  let match
  while ((match = codeBlockRegex.exec(text)) !== null) {
    const lang = match[1]
    const maybeFile = match[2]
    const code = match[3]
    if (maybeFile && maybeFile.includes('.')) {
      changes.push({
        path: maybeFile,
        status: 'modified',
        language: lang,
        diff: code,
      })
    }
  }

  if (changes.length > 0) {
    files.value = changes
    activeFile.value = changes[0].path
    showFiles.value = true
  }
}

function handleButton(action: string) {
  if (action === 'apply-changes' || action === 'view-diff') {
    showFiles.value = true
  }
}

function handleOpenFile(path: string) {
  showFiles.value = true
  activeFile.value = path
}

function handleAttach(kind: 'file' | 'image') {
  messages.value.push({
    id: Date.now().toString(),
    role: 'user',
    segments:
      kind === 'image'
        ? [{ type: 'image', src: 'https://placehold.co/400x200/1a1a2e/00e676?text=Image+Preview', alt: '上传的图片' }]
        : [{ type: 'text', content: '[已附加文件]' }],
    timestamp: Date.now(),
  })
}
</script>

<template>
  <AppShell :show-files="showFiles" @toggle-files="showFiles = !showFiles">
    <template #chat>
      <ChatPanel
        :messages="messages"
        :streaming-id="streamingId"
        :streaming-text="streamingText"
        @send="handleSend"
        @button="handleButton"
        @open-file="handleOpenFile"
        @attach="handleAttach"
        @voice-start="() => {}"
        @voice-stop="() => {}"
      />
    </template>
    <template #files>
      <FilePanel
        :files="files"
        :visible="showFiles"
        :active-file="activeFile"
        @close="showFiles = false"
        @select-file="activeFile = $event"
      />
    </template>
  </AppShell>
</template>

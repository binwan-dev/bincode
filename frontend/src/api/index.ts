const BASE = '/api'

export interface Settings {
  model: string
  temperature: number
  max_tokens: number
  system_prompt: string
  meta_check_interval: number
  max_context_messages: number
  has_api_key: boolean
}

export interface FileChange {
  path: string
  status: 'added' | 'modified' | 'removed'
  diff: string
  language: string
}

export type StreamEvent =
  | { type: 'text'; data: string }
  | { type: 'file_change'; data: FileChange }
  | { type: 'done' }

export async function fetchSettings(): Promise<Settings> {
  const res = await fetch(`${BASE}/settings`)
  if (!res.ok) throw new Error(`HTTP ${res.status}`)
  return res.json()
}

export async function updateSettings(update: Partial<Settings>): Promise<Settings> {
  const res = await fetch(`${BASE}/settings`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(update),
  })
  if (!res.ok) throw new Error(`HTTP ${res.status}`)
  return res.json()
}

export async function* streamChat(message: string): AsyncGenerator<StreamEvent> {
  const res = await fetch(`${BASE}/chat/stream`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ message }),
  })

  if (!res.ok) {
    const text = await res.text()
    throw new Error(`HTTP ${res.status}: ${text}`)
  }

  const reader = res.body?.getReader()
  if (!reader) throw new Error('No response body')

  const decoder = new TextDecoder()
  let buffer = ''
  let currentEvent = ''

  while (true) {
    const { done, value } = await reader.read()
    if (done) break

    buffer += decoder.decode(value, { stream: true })
    const lines = buffer.split('\n')
    buffer = lines.pop() ?? ''

    for (const line of lines) {
      if (line.startsWith('event: ')) {
        currentEvent = line.slice(7).trim()
      } else if (line.startsWith('data: ')) {
        const data = line.slice(6)
        if (currentEvent === 'file_change') {
          try {
            const change: FileChange = JSON.parse(data)
            yield { type: 'file_change', data: change }
          } catch {
            // malformed JSON, skip
          }
        } else if (currentEvent === 'done') {
          yield { type: 'done' }
          return
        } else {
          yield { type: 'text', data }
        }
        currentEvent = ''
      }
    }
  }

  if (buffer.startsWith('event: ')) {
    currentEvent = buffer.slice(7).trim()
    buffer = ''
  }
  if (buffer.startsWith('data: ') && currentEvent !== 'file_change' && currentEvent !== 'done') {
    const data = buffer.slice(6)
    yield { type: 'text', data }
  }
}

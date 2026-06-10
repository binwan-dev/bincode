export interface ChatMessage {
  id: string
  role: 'user' | 'assistant' | 'system'
  segments: MessageSegment[]
  timestamp: number
}

export type MessageSegment =
  | TextSegment
  | CodeSegment
  | ImageSegment
  | ButtonSegment
  | CollapsibleSegment
  | DocRefSegment

export interface TextSegment {
  type: 'text'
  content: string
}

export interface CodeSegment {
  type: 'code'
  content: string
  language: string
  fileName?: string
}

export interface ImageSegment {
  type: 'image'
  src: string
  alt: string
}

export interface ButtonSegment {
  type: 'button'
  label: string
  action: string
  variant: 'primary' | 'secondary' | 'danger'
}

export interface CollapsibleSegment {
  type: 'collapsible'
  title: string
  content: string
  defaultOpen?: boolean
}

export interface DocRefSegment {
  type: 'doc_ref'
  title: string
  path: string
  snippet: string
}

export interface FileChange {
  path: string
  status: 'added' | 'modified' | 'removed'
  diff: string
  language: string
}

export interface InputMode {
  type: 'text' | 'voice' | 'file' | 'image'
  active: boolean
}

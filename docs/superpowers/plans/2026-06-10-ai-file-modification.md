# AI 文件修改功能 实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 后端在 AI 响应后解析 JSON 工具调用，实际修改本地文件并生成 unified diff，通过 SSE 推送给前端展示。

**Architecture:** 后端新增 `agent/tool.rs` 负责解析执行工具调用 + 生成 diff；`agent/core.rs` 的 `finalize_response` 返回 `Vec<FileChange>`；`handler/chat.rs` 通过 SSE `event:file_change` 推送结果。前端 `api/index.ts` 解析多类型 SSE 事件，`Home.vue` 消费。

**Tech Stack:** Rust (Axum, serde_json, similar), TypeScript (Vue 3, Fetch API)

---

### Task 1: 添加 similar 依赖并编译验证

**Files:**
- Modify: `backend/Cargo.toml`

- [ ] **Step 1: 添加 similar crate**

```toml
similar = "3"
```

完整 `Cargo.toml` [dependencies] 部分最终应为：

```toml
[dependencies]
axum = { version = "0.8", features = ["macros"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }
tower-http = { version = "0.6", features = ["cors"] }
reqwest = { version = "0.12", features = ["json", "stream"] }
tokio-stream = "0.1"
futures = "0.3"
uuid = { version = "1", features = ["v4"] }
chrono = "0.4"
async-trait = "0.1"
similar = "3"
```

- [ ] **Step 2: 编译验证**

Run: `cargo build 2>&1`
Expected: 编译成功，`similar` crate 下载并编译通过。

- [ ] **Step 3: 提交**

```bash
git add backend/Cargo.toml backend/Cargo.lock
git commit -m "chore: add similar crate for diff generation"
```

---

### Task 2: 创建 agent/tool.rs — 工具调用引擎

**Files:**
- Create: `backend/src/agent/tool.rs`
- Modify: `backend/src/agent/mod.rs`

- [ ] **Step 1: 编写 tool.rs**

创建 `backend/src/agent/tool.rs`：

```rust
use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct FileChange {
    pub path: String,
    pub status: FileChangeStatus,
    pub diff: String,
    pub language: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileChangeStatus {
    Added,
    Modified,
    Removed,
}

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct ToolCall {
    #[serde(rename = "tool")]
    action: String,
    path: Option<String>,
    content: Option<String>,
}

fn detect_language(path: &str) -> &str {
    match std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
    {
        "rs" => "rust",
        "ts" | "tsx" => "typescript",
        "js" | "jsx" => "javascript",
        "vue" => "vue",
        "py" => "python",
        "go" => "go",
        "java" => "java",
        "css" => "css",
        "html" => "html",
        "json" => "json",
        "toml" => "toml",
        "yaml" | "yml" => "yaml",
        "md" => "markdown",
        "sql" => "sql",
        "sh" | "bash" => "bash",
        ext => ext,
    }
}

fn resolve_path(work_dir: &Path, relative: &str) -> Option<PathBuf> {
    let path = work_dir.join(relative);
    let canonical_dir = work_dir.canonicalize().ok()?;
    let canonical_path = path.canonicalize().unwrap_or(path.clone());
    if canonical_path.starts_with(&canonical_dir) || !path.exists() {
        Some(path)
    } else {
        None
    }
}

fn compute_diff(old: &str, new: &str) -> String {
    let diff = similar::TextDiff::from_lines(old, new);
    let mut buf = String::new();
    for op in diff.ops() {
        let iter = diff.iter_changes(op);
        for change in iter {
            let prefix = match change.tag() {
                similar::ChangeTag::Equal => " ",
                similar::ChangeTag::Insert => "+",
                similar::ChangeTag::Delete => "-",
            };
            buf.push_str(prefix);
            buf.push_str(change.value());
        }
    }
    buf
}

pub fn execute_tools(response: &str, work_dir: &Path) -> Vec<FileChange> {
    let mut changes = Vec::new();

    for line in response.lines() {
        let trimmed = line.trim();
        let call: ToolCall = match serde_json::from_str(trimmed) {
            Ok(c) => c,
            Err(_) => continue,
        };

        match call.action.as_str() {
            "write_file" => {
                let Some(path) = &call.path else { continue };
                let Some(content) = &call.content else { continue };

                let Some(full_path) = resolve_path(work_dir, path) else {
                    continue;
                };

                let language = detect_language(path).to_string();

                let old_content = std::fs::read_to_string(&full_path).unwrap_or_default();

                let parent = full_path.parent();
                if let Some(dir) = parent {
                    if !dir.exists() {
                        let _ = std::fs::create_dir_all(dir);
                    }
                }

                match std::fs::write(&full_path, content) {
                    Ok(_) => {
                        let diff = compute_diff(&old_content, content);
                        let status = if old_content.is_empty() {
                            FileChangeStatus::Added
                        } else {
                            FileChangeStatus::Modified
                        };
                        changes.push(FileChange {
                            path: path.clone(),
                            status,
                            diff,
                            language,
                        });
                    }
                    Err(e) => {
                        changes.push(FileChange {
                            path: path.clone(),
                            status: FileChangeStatus::Modified,
                            diff: format!("Error writing file: {e}"),
                            language,
                        });
                    }
                }
            }
            "delete_file" => {
                let Some(path) = &call.path else { continue };

                let Some(full_path) = resolve_path(work_dir, path) else {
                    continue;
                };

                let language = detect_language(path).to_string();

                match std::fs::read_to_string(&full_path) {
                    Ok(old_content) => {
                        let diff = compute_diff(&old_content, "");
                        let _ = std::fs::remove_file(&full_path);
                        changes.push(FileChange {
                            path: path.clone(),
                            status: FileChangeStatus::Removed,
                            diff,
                            language,
                        });
                    }
                    Err(_) => {
                        changes.push(FileChange {
                            path: path.clone(),
                            status: FileChangeStatus::Removed,
                            diff: format!("File not found: {path}"),
                            language,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    changes
}
```

- [ ] **Step 2: 更新 agent/mod.rs 添加模块声明**

Modified `backend/src/agent/mod.rs`:

```rust
pub mod core;
pub mod tool;
```

- [ ] **Step 3: 编译验证**

Run: `cargo build 2>&1`
Expected: 编译成功，无未使用变量警告（后续 task 会使用）。

- [ ] **Step 4: 提交**

```bash
git add backend/src/agent/tool.rs backend/src/agent/mod.rs
git commit -m "feat: add tool call execution engine"
```

---

### Task 3: 修改 agent/core.rs — 工作目录 + finalize 返回 FileChange

**Files:**
- Modify: `backend/src/agent/core.rs`

- [ ] **Step 1: 修改 CoreAgent 添加 work_dir 字段**

在 `backend/src/agent/core.rs` 第 1 行导入区添加：

```rust
use std::path::PathBuf;
use crate::agent::tool::{self, FileChange};
```

修改 `CoreAgent` struct（第 8-13 行），添加 `work_dir` 字段：

```rust
pub struct CoreAgent {
    provider: Arc<dyn LlmProvider>,
    config: Arc<RwLock<AppConfig>>,
    context: Arc<RwLock<Context>>,
    meta_check_enabled: bool,
    pub work_dir: PathBuf,
}
```

修改 `new` 函数签名和初始化（第 16-29 行）：

```rust
pub fn new(
    provider: Arc<dyn LlmProvider>,
    system_prompt: String,
    config: Arc<RwLock<AppConfig>>,
    work_dir: PathBuf,
) -> Self {
    let ctx = Context::new(system_prompt);

    Self {
        provider: provider.clone(),
        config,
        context: Arc::new(RwLock::new(ctx)),
        meta_check_enabled: true,
        work_dir,
    }
}
```

修改 `finalize_response` 签名和实现（第 59-79 行）：

```rust
pub async fn finalize_response(&self, content: String) -> Vec<FileChange> {
    {
        let mut ctx = self.context.write().await;
        ctx.add("assistant", content.clone());
    }

    let changes = tool::execute_tools(&content, &self.work_dir);

    if !self.meta_check_enabled {
        return changes;
    }

    let should_check = {
        let ctx = self.context.read().await;
        let cfg = self.config.read().await;
        let user_count = ctx.messages.iter().filter(|m| m.role == "user").count();
        user_count > 0 && user_count % cfg.meta_check_interval == 0
    };

    if should_check {
        self.run_meta_check().await;
    }

    changes
}
```

- [ ] **Step 2: 编译验证**

Run: `cargo build 2>&1`
Expected: 先报错 `router.rs` 中 `CoreAgent::new` 调用缺少 `work_dir` 参数（这会在 Task 4 修）。除此之外不应有其他错误。

- [ ] **Step 3: 提交**

```bash
git add backend/src/agent/core.rs
git commit -m "feat: add work_dir to CoreAgent, finalize_response returns FileChange"
```

---

### Task 4: 修改路由 — 传入 work_dir

**Files:**
- Modify: `backend/src/router.rs`
- Modify: `backend/src/handler/chat.rs`

- [ ] **Step 1: 修改 router.rs 传入 work_dir**

在 `backend/src/router.rs` 中 `create_router()` 函数，修改 `CoreAgent::new` 调用（第 40 行）：

```rust
let agent = Arc::new(CoreAgent::new(
    provider,
    cfg.system_prompt.clone(),
    config.clone(),
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
));
```

需要在使用语句区添加 `use std::path::PathBuf;`（第 1 行已有 `use std::sync::Arc;`，在附近加）：

```rust
use std::path::PathBuf;
use std::sync::Arc;
```

- [ ] **Step 2: 修改 handler/chat.rs 发送 file_change SSE 事件**

修改 `backend/src/handler/chat.rs` 的 tokio::spawn 闭包（第 35-57 行），改为发送 file_change 和 done 事件：

```rust
tokio::spawn(async move {
    let mut accumulated = String::new();
    let mut stream = Box::pin(stream);

    while let Some(result) = stream.next().await {
        match result {
            Ok(chunk) => {
                accumulated.push_str(&chunk);
                if tx.send(Ok(Event::default().data(chunk))).await.is_err() {
                    break;
                }
            }
            Err(e) => {
                let msg = format!("\n[Error: {e}]");
                let _ = tx.send(Ok(Event::default().data(msg))).await;
            }
        }
    }

    let changes = agent_clone.finalize_response(accumulated).await;

    for change in changes {
        let json = match serde_json::to_string(&change) {
            Ok(j) => j,
            Err(_) => continue,
        };
        let _ = tx
            .send(Ok(Event::default().event("file_change").data(json)))
            .await;
    }

    let _ = tx.send(Ok(Event::default().event("done"))).await;
});
```

- [ ] **Step 3: 编译验证**

Run: `cargo build 2>&1`
Expected: 编译成功，无错误。

- [ ] **Step 4: 提交**

```bash
git add backend/src/router.rs backend/src/handler/chat.rs
git commit -m "feat: wire up file_change SSE events in chat handler"
```

---

### Task 5: 修改 system prompt 告知 AI 工具调用格式

**Files:**
- Modify: `backend/src/config.rs`

- [ ] **Step 1: 更新 DEFAULT_SYSTEM_PROMPT**

修改 `backend/src/config.rs` 第 30-32 行：

```rust
const DEFAULT_SYSTEM_PROMPT: &str = r#"You are an AI coding assistant that can modify files. Follow these rules:

1. Provide clear, concise responses. Be thorough but avoid unnecessary verbosity.

2. When creating or modifying a file, output a JSON tool call on its own line:
   {"tool": "write_file", "path": "relative/path/to/file", "content": "the complete file content"}

3. When deleting a file, output:
   {"tool": "delete_file", "path": "relative/path/to/file"}

4. The JSON string for "content" must be properly escaped. Use \n for newlines, \" for quotes, \\ for backslashes.

5. Always show the complete file content, not just the changes.

6. Do not wrap tool calls in markdown code blocks. They must be plain JSON lines."#;
```

- [ ] **Step 2: 编译验证**

Run: `cargo build 2>&1`
Expected: 编译成功。

- [ ] **Step 3: 提交**

```bash
git add backend/src/config.rs
git commit -m "feat: update system prompt with tool call instructions"
```

---

### Task 6: 修改前端 API 层 — 支持多类型 SSE 事件

**Files:**
- Modify: `frontend/src/api/index.ts`

- [ ] **Step 1: 定义 StreamEvent 类型并重写 streamChat**

修改 `frontend/src/api/index.ts`，将 `streamChat` 改为返回 `AsyncGenerator<StreamEvent>`：

```ts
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
```

- [ ] **Step 2: 编译验证**

Run: `cd frontend && npx vue-tsc --noEmit 2>&1`
Expected: 可能会报 Home.vue 类型错误（因为那里还在用旧的 string generator），这个在 Task 7 修。不应有其他错误。

- [ ] **Step 3: 提交**

```bash
git add frontend/src/api/index.ts
git commit -m "feat: add StreamEvent types for multi-type SSE parsing"
```

---

### Task 7: 修改 Home.vue — 消费多类型 SSE 事件

**Files:**
- Modify: `frontend/src/views/Home.vue`

- [ ] **Step 1: 修改 Home.vue 导入和 handleSend**

修改 `frontend/src/views/Home.vue` script 部分：

```vue
<script setup lang="ts">
import { ref } from 'vue'
import type { ChatMessage } from '@/types'
import { streamChat, type FileChange, type StreamEvent } from '@/api'
import AppShell from '@/components/AppShell.vue'
import ChatPanel from '@/components/ChatPanel.vue'
import FilePanel from '@/components/FilePanel.vue'

const messages = ref<ChatMessage[]>([])
const files = ref<FileChange[]>([])
const showFiles = ref(false)
const activeFile = ref<string | null>(null)
const streamingId = ref<string | null>(null)
const streamingText = ref('')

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
      for await (const event of streamChat(text)) {
        if (event.type === 'text') {
          streamingText.value += event.data
          accumulated += event.data
        } else if (event.type === 'file_change') {
          files.value.push(event.data)
          showFiles.value = true
          if (!activeFile.value) {
            activeFile.value = event.data.path
          }
        } else if (event.type === 'done') {
          break
        }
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
  })()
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
```

关键变更点：
- 移除了本地 `FileChange` interface 定义（现在从 `@/api` 导入）
- 移除了 `parseFileChangesFromResponse` 函数
- `for await` 循环改为处理 `StreamEvent` 联合类型
- `file_change` 事件直接 push 到 `files` ref

- [ ] **Step 2: 编译验证**

Run: `cd frontend && npx vue-tsc --noEmit 2>&1`
Expected: 编译通过，无类型错误。

- [ ] **Step 3: 提交**

```bash
git add frontend/src/views/Home.vue
git commit -m "feat: consume file_change SSE events in Home.vue"
```

---

### Task 8: 端到端验证

**Files:** 无新文件

- [ ] **Step 1: 启动后端**

```bash
cd backend && cargo run 2>&1
```
Expected: 服务在 `0.0.0.0:3000` 启动成功。

- [ ] **Step 2: 启动前端**

```bash
cd frontend && npx vite 2>&1
```
Expected: Vite 在 `localhost:5173` 启动，成功代理 `/api`。

- [ ] **Step 3: 触发文件修改测试**

1. 打开 `http://localhost:5173`
2. 发送消息：`请在项目根目录创建一个 hello.txt，内容是 "Hello, World!"`
3. 观察：
   - 对话区域正常流式显示文本
   - 流结束后，右侧 Files 面板出现 `hello.txt`，状态为 `A`（Added）
   - diff 内容显示文件全部内容
4. 检查项目根目录是否确实生成了 `hello.txt`

- [ ] **Step 4: 覆盖测试**

发送消息：`请修改 hello.txt，在第二行加上 "This is a test."`
观察：
- diff 显示从旧内容到新内容的变化（+ 行显示新增）
- 文件实际被修改

发送消息：`请删除 hello.txt`
观察：
- diff 显示文件全部被删除（- 行）
- 文件实际被删除

- [ ] **Step 5: 提交**（如有必要调整）

无代码变更则跳过。

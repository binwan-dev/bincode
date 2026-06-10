# AI 文件修改功能设计

## 概述

让后端在收到 AI 响应后能够实际修改本地文件，并将变更结果（diff）实时推送给前端展示。

## AI 工具调用协议

### 系统提示词要求

在 system prompt 中指示 AI 以 JSON 格式声明文件操作：

```
当你需要创建或修改文件时，必须使用以下格式输出工具调用：

{"tool": "write_file", "path": "相对路径", "content": "文件完整内容"}

当你需要删除文件时：
{"tool": "delete_file", "path": "相对路径"}

工具调用 JSON 必须独占一行，且严格符合 JSON 语法。
```

### 工具类型

| action | 说明 | 参数 |
|--------|------|------|
| `write_file` | 创建或覆盖文件 | `path`(相对路径), `content`(完整内容) |
| `delete_file` | 删除文件 | `path`(相对路径) |

### 示例

AI 原始响应：
```
我来修改 main.rs。

{"tool": "write_file", "path": "src/main.rs", "content": "fn main() {\n    println!(\"hello\");\n}\n"}

{"tool": "write_file", "path": "src/lib.rs", "content": "pub fn add(a: i32, b: i32) -> i32 { a + b }\n"}
```

## SSE 协议扩展

当前协议：
```
data: <文本块>
data: [DONE]
```

扩展后：
```
data: <文本块>                    ← type 默认为 text
data: {"type":"text","data":""}   ← 显式类型
event: file_change
data: {"path":"...","status":"modified","diff":"...","language":"rust"}
event: done
```

### 事件类型

| event | data 格式 | 说明 |
|-------|----------|------|
| (无/默认) | 字符串 | 文本片段，向后兼容 |
| `file_change` | `FileChange` JSON | 单个文件变更 |
| `done` | 空 | 流结束标记 |

### FileChange 数据结构

```json
{
  "path": "src/main.rs",
  "status": "added | modified | removed",
  "diff": "unified diff 格式文本",
  "language": "rust"
}
```

## 后端改动

### 文件结构

```
backend/src/
├── agent/
│   ├── mod.rs          # 模块声明
│   ├── core.rs         # 修改：finalize_response 返回 Vec<FileChange>
│   └── tool.rs         # 新增：工具调用解析与执行
├── handler/
│   └── chat.rs         # 修改：发送 file_change 和 done 事件
```

### 模块职责

#### `agent/tool.rs` — 工具调用引擎

```rust
pub struct FileChange {
    pub path: String,
    pub status: FileChangeStatus,
    pub diff: String,
    pub language: String,
}

pub enum FileChangeStatus {
    Added,
    Modified,
    Removed,
}

/// 从 AI 响应文本中提取并执行所有工具调用
pub fn execute_tools(response: &str, work_dir: &Path) -> Vec<FileChange>;

/// 解析一行 JSON，返回 ToolCall
fn parse_tool_call(line: &str) -> Option<ToolCall>;

/// 计算 unified diff
fn compute_diff(old: &str, new: &str) -> String;
```

关键依赖：
- `serde_json` — 已有
- `similar` (crate) — 生成 unified diff

执行逻辑：
1. 按行扫描响应文本，尝试解析每行为 `{"tool":...,...}` JSON
2. 对 `write_file`：读取旧内容（如存在），写入新内容，生成 unified diff
3. 对 `delete_file`：删除文件，生成 diff（全量删除内容）
4. 返回 `Vec<FileChange>`

#### `agent/core.rs` — 修改

`finalize_response` 签名变更：
```rust
// 旧
pub async fn finalize_response(&self, content: String);
// 新
pub async fn finalize_response(&self, content: String) -> Vec<FileChange>;
```

流程：
1. 保存 assistant 回复到上下文（保持不变）
2. 调用 `tool::execute_tools(content, work_dir)` 执行文件操作
3. 触发 meta-check（保持不变）
4. 返回 `Vec<FileChange>`

新增字段：
```rust
pub struct CoreAgent {
    // ... 现有字段
    pub work_dir: PathBuf,  // 新增
}
```

#### `handler/chat.rs` — 修改

tokio::spawn 闭包末尾改为发送 file_change + done 事件：

```rust
// 流结束后
let changes = agent_clone.finalize_response(accumulated).await;

// 发送 file_change 事件
for change in changes {
    let json = serde_json::to_string(&change).unwrap();
    let _ = tx.send(Ok(Event::default().event("file_change").data(json))).await;
}

// 发送 done 事件
let _ = tx.send(Ok(Event::default().event("done"))).await;
```

去掉了 `[DONE]` 文本事件。

## 前端改动

### `api/index.ts`

`streamChat` 返回值改为 `AsyncGenerator<StreamEvent>`：

```ts
type StreamEvent =
  | { type: 'text'; data: string }
  | { type: 'file_change'; data: FileChange }
  | { type: 'done' }
```

解析逻辑：按行读取 response body，检测 `event:` 和 `data:` 行。

### `views/Home.vue`

`handleSend` 中修改流消费逻辑：

```ts
for await (const event of streamChat(text)) {
  if (event.type === 'text') {
    streamingText.value += event.data
    accumulated += event.data
  } else if (event.type === 'file_change') {
    files.value.push(event.data)
    showFiles.value = true
  }
}
```

移除 `parseFileChangesFromResponse` 函数。

### 无需改动的组件

- `FilePanel.vue` — 已按 `FileChange[]` 渲染
- `FileDiff.vue` — 已支持 unified diff 格式渲染
- `ChatPanel.vue` / `MessageBubble.vue` — 无需感知文件变更

## 数据流

```
用户输入 → POST /api/chat/stream
       → handler::chat::chat_stream
         → agent.process_message() → 流式文本 SSE
         → agent.finalize_response()
           → tool::execute_tools() → 写文件 + 生成 diff
           → 返回 Vec<FileChange>
         → 发送 event:file_change SSE
         → 发送 event:done SSE
前端 ← 接收 text/file_change/done 事件
     ← 更新 messages / files / streamingText
     ← FilePanel 展示 diff
```

## 错误处理

| 场景 | 处理 |
|------|------|
| JSON 解析失败 | 跳过该行，不影响文本流 |
| 文件写入失败 | 生成 error 类型的 FileChange，前端展示错误 |
| work_dir 不存在 | 跳过所有工具调用，在 FileChange 中记录错误 |
| 路径穿越 (../etc/passwd) | 拒绝执行，记录 FileChange error |

## 测试策略

### 后端单元测试 (`agent/tool.rs`)
- `parse_tool_call`：有效 JSON、无效 JSON、非 toolcall JSON
- `execute_tools`：write_file 新文件、write_file 覆盖、delete_file
- 路径穿越拒绝
- 文本中混合工具调用和普通内容

### 集成测试 (`handler/chat.rs`)
- 完整流程：发送消息 → 验证 SSE 中包含 file_change 事件
- 无工具调用时的向后兼容性

### 前端
- 手动端到端测试：发送 prompt 触发 AI 写文件 → 检查 FilePanel 展示

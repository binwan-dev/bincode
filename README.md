# Bincode

AI Agent 编程助手 — Rust 后端 + Vue 3 前端

## 架构

```
bincode/
├── backend/                # Rust Axum 后端
│   └── src/
│       ├── agent/          # CoreAgent 编排 + Meta agent 自动调参
│       ├── model/          # LLM Provider 抽象 (trait) + DeepSeek 实现
│       ├── memory/         # 对话上下文管理
│       ├── handler/        # SSE 流式 / 配置 API
│       ├── config.rs       # 配置持久化 (settings.json)
│       └── router.rs       # 路由注册
└── frontend/               # Vue 3 + TypeScript + Vite
    └── src/
        ├── components/     # ChatPanel / MessageBubble / FilePanel ...
        ├── api/            # SSE 流式 API 调用
        ├── types/          # 消息分段 / 文件变更类型
        └── views/          # Home 主页面
```

## 快速开始

### 后端

```bash
cd backend
DEEPSEEK_API_KEY=sk-xxx cargo run
# → http://localhost:3000
```

### 前端

```bash
cd frontend
npm install
npm run dev
# → http://localhost:5173
```

## API

| 端点 | 方法 | 说明 |
|------|------|------|
| `/api/chat/stream` | POST | SSE 流式对话 |
| `/api/settings` | GET/POST | 配置查询/更新 |
| `/api/health` | GET | 健康检查 |

## 特性

- **Agent 架构** — CoreAgent 编排对话，LLM Provider 抽象支持多模型切换
- **Meta Agent 自动调参** — 每 N 轮自动评估并调整 temperature / max_tokens / system_prompt
- **SSE 流式输出** — 逐字打字机效果
- **多模态输入** — 文字 / 语音 / 文件 / 图片入口
- **富文本消息** — 代码块、图片、折叠区、文档引用、操作按钮
- **文件面板** — 右侧实时查看 AI 修改的文件 diff
- **Terminal Industrial 设计** — JetBrains Mono 字体、霓虹绿主题、暗黑终端风

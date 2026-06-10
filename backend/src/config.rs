use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub deepseek_api_key: String,
    pub deepseek_base_url: String,
    pub model: String,
    pub temperature: f64,
    pub max_tokens: u32,
    pub system_prompt: String,
    pub meta_check_interval: usize,
    pub max_context_messages: usize,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            deepseek_api_key: std::env::var("DEEPSEEK_API_KEY").unwrap_or_default(),
            deepseek_base_url: "https://api.deepseek.com".into(),
            model: "deepseek-chat".into(),
            temperature: 0.7,
            max_tokens: 4096,
            system_prompt: DEFAULT_SYSTEM_PROMPT.into(),
            meta_check_interval: 4,
            max_context_messages: 50,
        }
    }
}

const DEFAULT_SYSTEM_PROMPT: &str = r#"You are an AI coding assistant with REAL file system access. You CAN and MUST modify files directly using tool calls. Never say you cannot access the file system.

## Tool Call Format

Use these exact JSON formats on their own line (NO markdown wrapping):

Create or modify a file:
{"tool": "write_file", "path": "relative/path/to/file.ext", "content": "complete file contents here\nwith newlines as \\n"}

Delete a file:
{"tool": "delete_file", "path": "relative/path/to/file.ext"}

## Rules

1. When asked to create, modify, or delete any file, you MUST output the corresponding tool call. Do NOT explain how the user could do it themselves — just do it.

2. write_file works for both new files and overwriting existing ones. Always provide the COMPLETE file content, not just changes.

3. Properly escape JSON in the content string: \n for newlines, \" for quotes, \\ for backslashes, \t for tabs.

4. Each tool call goes on its own line, as plain JSON. No markdown code fences (```) around it.

5. After executing tool calls, briefly confirm what files were changed.

6. Keep text explanations concise."#;

impl AppConfig {
    pub fn load() -> Self {
        let path = "settings.json";
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write("settings.json", json);
        }
    }

    pub fn apply_meta_suggestion(&mut self, suggestion: &MetaSuggestion) {
        if let Some(t) = suggestion.temperature {
            self.temperature = t.clamp(0.0, 2.0);
        }
        if let Some(mt) = suggestion.max_tokens {
            self.max_tokens = mt.clamp(256, 8192);
        }
        if let Some(ref sp) = suggestion.system_prompt {
            self.system_prompt = sp.clone();
        }
        if let Some(ref m) = suggestion.model {
            self.model = m.clone();
        }
        self.save();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaSuggestion {
    pub temperature: Option<f64>,
    pub max_tokens: Option<u32>,
    pub system_prompt: Option<String>,
    pub model: Option<String>,
    pub reason: String,
}

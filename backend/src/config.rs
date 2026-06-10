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

const DEFAULT_SYSTEM_PROMPT: &str = r#"You are an AI coding assistant that can modify files. Follow these rules:

1. Provide clear, concise responses. Be thorough but avoid unnecessary verbosity.

2. When creating or modifying a file, output a JSON tool call on its own line:
   {"tool": "write_file", "path": "relative/path/to/file", "content": "the complete file content"}

3. When deleting a file, output:
   {"tool": "delete_file", "path": "relative/path/to/file"}

4. The JSON string for "content" must be properly escaped. Use \n for newlines, \" for quotes, \\ for backslashes.

5. Always show the complete file content, not just the changes.

6. Do not wrap tool calls in markdown code blocks. They must be plain JSON lines."#;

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

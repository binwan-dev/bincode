use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::agent::tool::{self, FileChange};
use crate::config::{AppConfig, MetaSuggestion};
use crate::memory::Context;
use crate::model::LlmProvider;

pub struct CoreAgent {
    provider: Arc<dyn LlmProvider>,
    config: Arc<RwLock<AppConfig>>,
    context: Arc<RwLock<Context>>,
    meta_check_enabled: bool,
    pub work_dir: PathBuf,
}

impl CoreAgent {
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

    pub async fn process_message(
        &self,
        user_message: String,
    ) -> Result<impl futures::Stream<Item = Result<String, String>> + Unpin, String> {
        {
            let mut ctx = self.context.write().await;
            ctx.add("user", user_message.clone());

            let cfg = self.config.read().await;
            ctx.system_prompt = cfg.system_prompt.clone();
            ctx.trim(cfg.max_context_messages);
        }

        let messages = {
            let ctx = self.context.read().await;
            ctx.to_api_messages()
        };

        let (temperature, max_tokens, model) = {
            let cfg = self.config.read().await;
            (cfg.temperature, cfg.max_tokens, cfg.model.clone())
        };

        self.provider
            .chat_stream(messages, temperature, max_tokens, &model)
            .await
    }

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

    async fn run_meta_check(&self) {
        let (api_key, _base_url, model) = {
            let cfg = self.config.read().await;
            (
                cfg.deepseek_api_key.clone(),
                cfg.deepseek_base_url.clone(),
                cfg.model.clone(),
            )
        };

        if api_key.is_empty() {
            return;
        }

        let current_settings = {
            let cfg = self.config.read().await;
            format!(
                "Current: temperature={}, max_tokens={}, model={}\nSystem: {}",
                cfg.temperature, cfg.max_tokens, cfg.model, cfg.system_prompt
            )
        };

        let meta_messages = vec![
            crate::model::ChatMessage {
                role: "system".into(),
                content: META_SYSTEM_PROMPT.into(),
            },
            crate::model::ChatMessage {
                role: "user".into(),
                content: format!("Evaluate: {current_settings}"),
            },
        ];

        let resp = match self.provider.chat(meta_messages, 0.1, 1024, &model).await {
            Ok(r) => r,
            Err(_) => return,
        };

        let json_str = resp.trim();
        let suggestion: MetaSuggestion = match serde_json::from_str(json_str) {
            Ok(s) => s,
            Err(_) => return,
        };

        let changed = suggestion.temperature.is_some()
            || suggestion.max_tokens.is_some()
            || suggestion.system_prompt.is_some()
            || suggestion.model.is_some();

        if changed {
            let mut cfg = self.config.write().await;
            cfg.apply_meta_suggestion(&suggestion);
            println!("[Meta] Auto-adjusted: {}", suggestion.reason);
        }
    }
}

const META_SYSTEM_PROMPT: &str = r#"You are a configuration tuning AI. Analyze and suggest optimal LLM parameters. Output ONLY valid JSON, no explanation:

{
  "temperature": <0.0-2.0 or null>,
  "max_tokens": <256-8192 or null>,
  "system_prompt": "<new prompt or null>",
  "model": "<model name or null>",
  "reason": "<brief reason>"
}

Rules:
- Higher temp (0.7-1.2) = creative/chat. Lower (0.1-0.4) = code/precision
- Higher max_tokens = long responses needed. Lower = short answers
- Adjust system_prompt if assistant style needs correction
- null = no change needed. If all null, reason = "no changes needed""#;

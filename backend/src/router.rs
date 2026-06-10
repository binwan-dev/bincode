use std::path::PathBuf;
use std::sync::Arc;

use axum::{Router, extract::FromRef, routing::{get, post}};
use tokio::sync::RwLock;

use crate::agent::core::CoreAgent;
use crate::config::AppConfig;
use crate::handler;
use crate::model::deepseek::DeepSeekProvider;

#[derive(Clone)]
pub struct AppState {
    pub agent: Arc<CoreAgent>,
    pub config: Arc<RwLock<AppConfig>>,
}

impl FromRef<AppState> for Arc<CoreAgent> {
    fn from_ref(state: &AppState) -> Self {
        state.agent.clone()
    }
}

impl FromRef<AppState> for Arc<RwLock<AppConfig>> {
    fn from_ref(state: &AppState) -> Self {
        state.config.clone()
    }
}

pub fn create_router() -> Router {
    let cfg = AppConfig::load();
    let config = Arc::new(RwLock::new(cfg.clone()));

    let provider: Arc<dyn crate::model::LlmProvider> = {
        Arc::new(DeepSeekProvider::new(
            cfg.deepseek_api_key.clone(),
            cfg.deepseek_base_url.clone(),
        ))
    };

    let agent = Arc::new(CoreAgent::new(
        provider,
        cfg.system_prompt.clone(),
        config.clone(),
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    ));

    let state = AppState { agent, config };

    Router::new()
        .route("/api/health", get(health))
        .route("/api/chat/stream", post(handler::chat::chat_stream))
        .route("/api/settings", get(handler::settings::get_settings))
        .route("/api/settings", post(handler::settings::update_settings))
        .with_state(state)
}

async fn health() -> &'static str {
    "OK"
}

use std::sync::Arc;

use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::config::AppConfig;

#[derive(Serialize)]
pub struct SettingsResponse {
    pub model: String,
    pub temperature: f64,
    pub max_tokens: u32,
    pub system_prompt: String,
    pub meta_check_interval: usize,
    pub max_context_messages: usize,
    pub has_api_key: bool,
}

#[derive(Deserialize)]
pub struct SettingsUpdate {
    pub temperature: Option<f64>,
    pub max_tokens: Option<u32>,
    pub system_prompt: Option<String>,
    pub meta_check_interval: Option<usize>,
    pub max_context_messages: Option<usize>,
}

pub async fn get_settings(
    State(config): State<Arc<RwLock<AppConfig>>>,
) -> Json<SettingsResponse> {
    let cfg = config.read().await;
    Json(SettingsResponse {
        model: cfg.model.clone(),
        temperature: cfg.temperature,
        max_tokens: cfg.max_tokens,
        system_prompt: cfg.system_prompt.clone(),
        meta_check_interval: cfg.meta_check_interval,
        max_context_messages: cfg.max_context_messages,
        has_api_key: !cfg.deepseek_api_key.is_empty(),
    })
}

pub async fn update_settings(
    State(config): State<Arc<RwLock<AppConfig>>>,
    Json(update): Json<SettingsUpdate>,
) -> Json<SettingsResponse> {
    let mut cfg = config.write().await;

    if let Some(t) = update.temperature {
        cfg.temperature = t.clamp(0.0, 2.0);
    }
    if let Some(mt) = update.max_tokens {
        cfg.max_tokens = mt.clamp(256, 8192);
    }
    if let Some(sp) = update.system_prompt {
        cfg.system_prompt = sp;
    }
    if let Some(mci) = update.meta_check_interval {
        cfg.meta_check_interval = mci.clamp(1, 50);
    }
    if let Some(mcm) = update.max_context_messages {
        cfg.max_context_messages = mcm.clamp(4, 200);
    }

    cfg.save();

    Json(SettingsResponse {
        model: cfg.model.clone(),
        temperature: cfg.temperature,
        max_tokens: cfg.max_tokens,
        system_prompt: cfg.system_prompt.clone(),
        meta_check_interval: cfg.meta_check_interval,
        max_context_messages: cfg.max_context_messages,
        has_api_key: !cfg.deepseek_api_key.is_empty(),
    })
}

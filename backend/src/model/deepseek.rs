use async_trait::async_trait;
use futures::StreamExt;
use reqwest::Client;

use super::*;

pub struct DeepSeekProvider {
    client: Client,
    api_key: String,
    base_url: String,
}

impl DeepSeekProvider {
    pub fn new(api_key: String, base_url: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url,
        }
    }
}

#[async_trait]
impl LlmProvider for DeepSeekProvider {
    async fn chat(
        &self,
        messages: Vec<ChatMessage>,
        temperature: f64,
        max_tokens: u32,
        model: &str,
    ) -> Result<String, String> {
        let url = format!("{}/v1/chat/completions", self.base_url);
        let body = ChatCompletionRequest {
            model: model.to_string(),
            messages,
            temperature,
            max_tokens,
            stream: false,
        };

        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("HTTP error: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("API error {status}: {text}"));
        }

        let data: ChatCompletionResponse = resp
            .json()
            .await
            .map_err(|e| format!("Parse error: {e}"))?;

        data.choices
            .first()
            .and_then(|c| c.message.as_ref())
            .map(|m| m.content.clone())
            .ok_or_else(|| "No response content".into())
    }

    async fn chat_stream(
        &self,
        messages: Vec<ChatMessage>,
        temperature: f64,
        max_tokens: u32,
        model: &str,
    ) -> Result<Box<dyn futures::Stream<Item = Result<String, String>> + Unpin + Send>, String> {
        let url = format!("{}/v1/chat/completions", self.base_url);
        let body = ChatCompletionRequest {
            model: model.to_string(),
            messages,
            temperature,
            max_tokens,
            stream: true,
        };

        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("HTTP error: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("API error {status}: {text}"));
        }

        let stream = resp.bytes_stream().map(|chunk| {
            let bytes = chunk.map_err(|e| format!("Stream error: {e}"))?;
            let text = String::from_utf8_lossy(&bytes);

            let mut content = String::new();
            for line in text.lines() {
                if let Some(data) = line.strip_prefix("data: ") {
                    if data == "[DONE]" {
                        break;
                    }
                    if let Ok(chunk) = serde_json::from_str::<ChatCompletionChunk>(data) {
                        if let Some(delta) = chunk.choices.first().and_then(|c| c.delta.as_ref()) {
                            if let Some(ref c) = delta.content {
                                content.push_str(c);
                            }
                        }
                    }
                }
            }
            Ok(content)
        });

        Ok(Box::new(stream))
    }
}

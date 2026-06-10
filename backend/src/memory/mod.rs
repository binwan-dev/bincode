use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Context {
    pub messages: Vec<ContextMessage>,
    pub system_prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextMessage {
    pub role: String,
    pub content: String,
}

impl Context {
    pub fn new(system_prompt: String) -> Self {
        Self {
            messages: Vec::new(),
            system_prompt,
        }
    }

    pub fn add(&mut self, role: &str, content: String) {
        self.messages.push(ContextMessage {
            role: role.to_string(),
            content,
        });
    }

    pub fn to_api_messages(&self) -> Vec<crate::model::ChatMessage> {
        let mut msgs: Vec<crate::model::ChatMessage> = vec![crate::model::ChatMessage {
            role: "system".into(),
            content: self.system_prompt.clone(),
        }];
        for m in &self.messages {
            msgs.push(crate::model::ChatMessage {
                role: m.role.clone(),
                content: m.content.clone(),
            });
        }
        msgs
    }

    pub fn trim(&mut self, max: usize) {
        let total = self.messages.len();
        if total > max {
            let excess = total - max;
            self.messages.drain(0..excess);
        }
    }

    #[allow(dead_code)]
    pub fn recent_user_messages(&self, count: usize) -> Vec<&ContextMessage> {
        self.messages
            .iter()
            .rev()
            .filter(|m| m.role == "user")
            .take(count)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }
}

use std::sync::Arc;

use axum::{
    extract::State,
    response::sse::{Event, Sse},
    Json,
};
use futures::StreamExt;
use serde::Deserialize;
use tokio_stream::wrappers::ReceiverStream;

use crate::agent::core::CoreAgent;

#[derive(Deserialize)]
pub struct ChatRequest {
    pub message: String,
}

pub async fn chat_stream(
    State(agent): State<Arc<CoreAgent>>,
    Json(req): Json<ChatRequest>,
) -> Sse<ReceiverStream<Result<Event, std::convert::Infallible>>> {
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<Event, std::convert::Infallible>>(64);

    let agent_clone = agent.clone();

    let stream = match agent.process_message(req.message).await {
        Ok(s) => s,
        Err(e) => {
            let _ = tx.send(Ok(Event::default().data(format!("Error: {e}")))).await;
            return Sse::new(ReceiverStream::new(rx));
        }
    };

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

    Sse::new(ReceiverStream::new(rx))
}

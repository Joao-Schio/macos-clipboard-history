use std::sync::Arc;

use crate::{Writer, clipboard_manager::ClipboardRequest, history::ManagerRequest};



pub struct ContentManager {
    clip_channel : Writer<ClipboardRequest>,
    history_channel : Writer<ManagerRequest>,
    last : Arc<str>,
}

impl ContentManager {
    pub fn new(clip_channel : Writer<ClipboardRequest>, history_channel : Writer<ManagerRequest>) -> Self {
        Self { clip_channel, history_channel, last: Arc::from("") }
    }

    pub async fn start(&mut self) -> tokio::io::Result<()> {
        loop {
            let (writer, reader) = tokio::sync::oneshot::channel();
            let _ = self.clip_channel.send(
                ClipboardRequest::Get { response: writer }
            ).await;

            if let Ok(candidate) = reader.await {
                if self.last.as_ref() != candidate.as_str() {
                    let new: Arc<str> = candidate.into();
                    let _ = self.history_channel.send(
                        ManagerRequest::Add { content: new.clone() }
                    );
                    self.last = new;
                }
            }


            tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;
        }
    }
} 
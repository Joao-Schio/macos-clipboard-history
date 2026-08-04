use std::sync::Arc;

use crate::{
    clipboard_manager::ClipboardRequest,
    history::ManagerRequest,
    Writer,
};

pub struct ContentManager {
    clip_channel: Writer<ClipboardRequest>,
    history_channel: Writer<ManagerRequest>,
    last: Arc<str>,
}

impl ContentManager {
    pub fn new(
        clip_channel: Writer<ClipboardRequest>,
        history_channel: Writer<ManagerRequest>,
    ) -> Self {
        Self {
            clip_channel,
            history_channel,
            last: Arc::from(""),
        }
    }

    pub async fn start(&mut self) -> tokio::io::Result<()> {
        loop {
            let (writer, reader) = tokio::sync::oneshot::channel();
            let _ = self
                .clip_channel
                .send(ClipboardRequest::Get { response: writer })
                .await;

            if let Ok(candidate) = reader.await {
                if self.last.as_ref() != candidate.as_str() {
                    let content: Arc<str> = candidate.into();
                    self.last = Arc::clone(&content);

                    if self
                        .history_channel
                        .send(ManagerRequest::Add { content })
                        .await
                        .is_err()
                    {
                        return Ok(());
                    }
                }
            }

            tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;
        }
    }
}

use std::{collections::VecDeque, sync::Arc};

use tokio::sync::oneshot;

use crate::Reader;

pub enum ManagerRequest {
    Add {
        content: Arc<str>,
    },
    Retrieve {
        response_channel: oneshot::Sender<Vec<Arc<str>>>,
    },
    Clean,
}

pub struct HistoryManager {
    history: VecDeque<Arc<str>>,
    requests: Reader<ManagerRequest>,
    max_size: usize,
}

impl HistoryManager {
    pub fn new(requests: Reader<ManagerRequest>) -> Self {
        Self {
            history: VecDeque::new(),
            requests,
            max_size: 200,
        }
    }

    pub fn new_with_size(requests: Reader<ManagerRequest>, max_size: usize) -> Self {
        Self {
            history: VecDeque::new(),
            requests,
            max_size,
        }
    }

    fn find_and_remove(&mut self, content: &str) {
        if let Some(index) = self
            .history
            .iter()
            .position(|entry| entry.as_ref() == content)
        {
            self.history.remove(index);
        }
    }

    pub async fn start(&mut self) -> tokio::io::Result<()> {
        while let Some(request) = self.requests.recv().await {
            match request {
                ManagerRequest::Add { content } => {
                    self.find_and_remove(content.as_ref());
                    self.history.push_front(content);

                    if self.history.len() > self.max_size {
                        self.history.pop_back();
                    }
                }
                ManagerRequest::Retrieve { response_channel } => {
                    let snapshot = self.history.iter().cloned().collect();
                    let _ = response_channel.send(snapshot);
                }
                ManagerRequest::Clean => {
                    self.history.clear();
                }
            }
        }

        Ok(())
    }
}

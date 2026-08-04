use std::{collections::VecDeque, sync::Arc};
use tokio::sync::oneshot;
use crate::Reader;

pub enum ManagerRequest {
    Add{content : Arc<str>},
    Retrieve {response_channel : oneshot::Sender<VecDeque<Arc<str>>>},
    Clean
}

pub struct HistoryManager {
    history : VecDeque<Arc<str>>,
    requests : Reader<ManagerRequest>,
    max_size : usize
}


impl HistoryManager {
    pub fn new(requests : Reader<ManagerRequest>) -> Self {
        Self { history: VecDeque::new(), requests, max_size : 200 }
    }

    pub fn new_with_size(requests : Reader<ManagerRequest>, max_size : usize) -> Self {
        Self {history: VecDeque::new(), requests, max_size}
    }


    pub async fn start(&mut self) -> tokio::io::Result<()> {
        while let Some(req) = self.requests.recv().await {
            match req {
                ManagerRequest::Add { content } => {
                    self.history.push_front(content);
                    if self.history.len() > self.max_size {
                        let _ = self.history.pop_back();
                    }
                },
                ManagerRequest::Retrieve { response_channel } => {
                    let _ = response_channel.send(self.history.clone());
                },
                ManagerRequest::Clean => {
                    self.history.clear();
                }
            }
        }
        Ok(())
    } 
}

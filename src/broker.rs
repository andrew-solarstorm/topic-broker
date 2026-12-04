use crate::topics::Topic;
use anyhow::Result;
use bytes::Bytes;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::broadcast;

#[derive(Default)]
pub struct Broker {
    topics: Arc<Mutex<HashMap<Topic, broadcast::Sender<Bytes>>>>,
}

impl Broker {
    pub fn new() -> Self {
        Self {
            topics: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn subscribe(&self, topic: Topic) -> Result<broadcast::Receiver<Bytes>> {
        let rx = self.topic(topic)?;
        Ok(rx.subscribe())
    }

    pub fn topic(&self, topic: Topic) -> Result<broadcast::Sender<Bytes>> {
        let tx = self
            .topics
            .lock()
            .unwrap()
            .entry(topic)
            .or_insert_with(|| {
                let (tx, _rx) = broadcast::channel::<Bytes>(1024);
                tx
            })
            .clone();

        Ok(tx)
    }
}

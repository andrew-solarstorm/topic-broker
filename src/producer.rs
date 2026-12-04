use crate::{broker::Broker, payload::Payload, wire};
use anyhow::Result;
use bytes::BytesMut;
use std::sync::Arc;
use tokio::net::TcpStream;

pub async fn produce(mut stream: TcpStream, broker: Arc<Broker>) -> Result<()> {
    let mut buf = BytesMut::with_capacity(8 * 1024);
    loop {
        let msg_frame = wire::read_frame(&mut stream, &mut buf).await?;

        let Some(raw) = msg_frame else {
            return Ok(());
        };
        let payload = Payload::decode(raw)?;

        if let Payload::Message { topic, raw } = payload {
            let tx = broker.topic(topic)?;
            let _ = tx.send(raw);
        }
    }
}

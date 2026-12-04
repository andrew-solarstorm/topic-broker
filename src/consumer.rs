use anyhow::Result;
use std::sync::Arc;
use tokio::net::TcpStream;

use crate::{broker::Broker, topics::Topic, wire};

pub async fn consume(mut stream: TcpStream, topic: Topic, broker: Arc<Broker>) -> Result<()> {
    let receiver = broker.subscribe(topic)?;
    let mut rx = receiver;
    loop {
        let data = rx.recv().await?;
        if let Err(err) = wire::write_frame(&mut stream, data).await {
            println!("ERROR: {}", err);
            break;
        };
    }

    Ok(())
}

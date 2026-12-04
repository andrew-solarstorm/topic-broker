use anyhow::Result;
use std::{sync::Arc, time::Duration};
use tokio::{io::AsyncReadExt, net::TcpStream, sync::broadcast::error::RecvError, time::timeout};

use crate::{broker::Broker, topics::Topic, wire};

pub async fn consume(mut stream: TcpStream, topic: Topic, broker: Arc<Broker>) -> Result<()> {
    let receiver = broker.subscribe(topic)?;
    let mut rx = receiver;
    let (mut reader, mut writer) = stream.split();
    let mut discard = [0u8; 8];

    loop {
        tokio::select! {
            msg = rx.recv() => match msg {
                Ok(data) => timeout(
                    Duration::from_secs(10),
                    wire::write_frame(&mut writer, data),
                ).await??,
                Err(RecvError::Lagged(n)) => {
                    eprintln!("consumer lagged, skipped {n} message")
                },
                Err(RecvError::Closed) => break,
            },
            read = reader.read(&mut discard) => if read? == 0 {
                println!("consumer of {topic} closed the connection");
                break;
            }
        }
    }

    Ok(())
}

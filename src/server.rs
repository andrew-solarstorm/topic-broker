use std::{sync::Arc, time::Duration};

use crate::{
    broker::Broker,
    consumer,
    payload::{self, Payload},
    producer, wire,
};
use anyhow::Result;
use bytes::BytesMut;
use tokio::{
    net::{TcpListener, TcpStream},
    time::sleep,
};

pub async fn serve(listener: TcpListener, broker: Arc<Broker>) -> Result<()> {
    loop {
        match listener.accept().await {
            Ok((stream, addr)) => {
                println!("{addr} connected");
                let broker = Arc::clone(&broker);
                tokio::spawn(async move {
                    if let Err(err) = handle_connection(stream, broker).await {
                        eprintln!("{addr}: {err:#}");
                    }
                });
            }
            Err(err) => {
                eprintln!("accept failed: {err}");
                sleep(Duration::from_millis(100)).await;
            }
        }
    }
}

pub async fn handle_connection(mut stream: TcpStream, broker: Arc<Broker>) -> Result<()> {
    let mut buf = BytesMut::with_capacity(8 * 1024);
    let frame = wire::read_frame(&mut stream, &mut buf).await?;
    let Some(frame) = frame else {
        return Ok(());
    };

    let payload = Payload::decode(frame)?;

    if let Payload::Subsribe { topic, role } = payload {
        match role {
            payload::Role::Producer => producer::produce(stream, broker).await?,
            payload::Role::Consumer => consumer::consume(stream, topic, broker).await?,
        };
    }

    Ok(())
}

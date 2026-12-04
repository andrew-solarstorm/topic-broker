use anyhow::Result;
use bytes::{Buf, BufMut, Bytes, BytesMut};

use crate::topics::Topic;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Producer = 0,
    Consumer = 1,
}

impl TryFrom<u8> for Role {
    type Error = anyhow::Error;

    fn try_from(value: u8) -> Result<Self> {
        let r = match value {
            0 => Role::Producer,
            1 => Role::Consumer,
            _ => anyhow::bail!("Invalid Role: {value}"),
        };

        Ok(r)
    }
}

mod payload_type {
    pub const SUBSCRIBE: u8 = 0;
    pub const MESSAGE: u8 = 1;
}

pub enum Payload {
    // byte layout: [1 byte payload type] [1 byte topic] [1 byte role]
    Subsribe { topic: Topic, role: Role },
    // byte layout: [1 byte payload type] [4 byte data length] [N bytes data]
    Message { topic: Topic, raw: Bytes },
}

impl Payload {
    pub fn encode(&self, buf: &mut BytesMut) -> Result<()> {
        match self {
            Payload::Subsribe { topic, role } => {
                buf.put_u8(payload_type::SUBSCRIBE);
                buf.put_u8(topic.to_u8());
                buf.put_u8(*role as u8);
            }
            Payload::Message { topic, raw } => {
                buf.put_u8(payload_type::MESSAGE);
                buf.put_u8(topic.to_u8());
                buf.put_slice(raw);
            }
        }

        Ok(())
    }

    pub fn decode(mut buf: Bytes) -> Result<Self> {
        match buf.get_u8() {
            payload_type::SUBSCRIBE => Ok(Payload::Subsribe {
                topic: Topic::from_u8(buf.get_u8()),
                role: Role::try_from(buf.get_u8())?,
            }),
            payload_type::MESSAGE => {
                let topic = Topic::from_u8(buf.get_u8());
                Ok(Payload::Message { topic, raw: buf })
            }
            _ => anyhow::bail!("Unknown payload"),
        }
    }
}

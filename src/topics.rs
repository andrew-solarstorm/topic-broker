use std::fmt::Display;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Topic {
    Account = 1,
    Transaction = 2,
    Deshred = 3,
    Entry = 4,
    Slot = 5,
    Block = 6,
    UnKnown { v: u8 } = 7,
}

impl Topic {
    pub fn to_u8(&self) -> u8 {
        match self {
            Topic::Account => 1u8,
            Topic::Transaction => 2u8,
            Topic::Deshred => 3u8,
            Topic::Entry => 4u8,
            Topic::Slot => 5u8,
            Topic::Block => 6u8,
            Topic::UnKnown { v } => *v,
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Topic::Account,
            2 => Topic::Transaction,
            3 => Topic::Deshred,
            4 => Topic::Entry,
            5 => Topic::Slot,
            6 => Topic::Block,
            _ => Topic::UnKnown { v },
        }
    }
}

impl Display for Topic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Topic::Account => f.write_str("Account"),
            Topic::Transaction => f.write_str("Transaction"),
            Topic::Deshred => f.write_str("Deshred"),
            Topic::Entry => f.write_str("Entry"),
            Topic::Slot => f.write_str("Slot"),
            Topic::Block => f.write_str("Block"),
            Topic::UnKnown { v } => write!(f, "Unknown: {}", v),
        }
    }
}

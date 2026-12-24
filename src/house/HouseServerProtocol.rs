pub const DISCOVER: &[u8] = b"BLACK JACK?";
pub const DISCOVER_ACK: &[u8] = b"BLACK JACK!";

pub const PING: &[u8] = DISCOVER;
pub const PONG: &[u8] = DISCOVER_ACK;

pub const LIST_TABLES: &[u8] = b"LIST_TABLES";

pub const BASIC_TABLE: &[u8] = b"BASIC";
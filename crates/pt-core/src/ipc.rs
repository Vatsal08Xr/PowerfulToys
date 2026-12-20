//! Inter-process / inter-component message contracts.
//!
//! Utilities and a future host process exchange messages typed here. Keeping
//! the contracts in `core` means every crate agrees on the shape of a command
//! without depending on each other.
//!
//! All messages serialize to JSON via serde so they can travel over pipes,
//! sockets, or the clipboard.

use serde::{Deserialize, Serialize};

use crate::error::PowerfulToysResult;

/// A command a utility or host can issue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum Message {
    /// Request a utility to show/hide its UI.
    ToggleUi { utility: String },
    /// Request to quit the application/utility.
    Quit { code: i32 },
    /// Generic utility-specific payload, forwarded as-is.
    Utility { utility: String, payload: Value },
}

/// Generic JSON value used inside [`Message::Utility`].
pub type Value = serde_json::Value;

/// A reply to a message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum Reply {
    Ok { value: Option<Value> },
    Err { code: u16, message: String },
}

/// Trait for anything that can send and receive messages.
pub trait MessageBus: Send + Sync {
    fn send(&self, message: Message) -> PowerfulToysResult<()>;
    fn receive(&self) -> PowerfulToysResult<Option<Reply>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_serializes_to_json() {
        let msg = Message::ToggleUi {
            utility: "color-picker".into(),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("color-picker"));
        assert!(json.contains("ToggleUi"));

        let back: Message = serde_json::from_str(&json).unwrap();
        assert_eq!(back, msg);
    }

    #[test]
    fn reply_round_trip() {
        let reply = Reply::Err {
            code: 404,
            message: "not found".into(),
        };
        let json = serde_json::to_string(&reply).unwrap();
        let back: Reply = serde_json::from_str(&json).unwrap();
        assert_eq!(back, reply);
    }
}

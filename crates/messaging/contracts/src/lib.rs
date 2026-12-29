// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-messaging-contracts
//!
//! Wire types for Lend8:Messaging: the deal chat message with its references,
//! details, documents and moderation status.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One document attached to a message.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MessageDocument {
    /// Object key or URL.
    pub file: String,
    /// Description.
    pub description: String,
}

/// The references a message carries.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct References {
    /// The deal the message is about, when known.
    pub topic_id: Option<Uuid>,
    /// The chat thread identifier.
    pub chat_id: Option<Uuid>,
    /// The sender.
    pub from_id: Uuid,
    /// The receiver.
    pub to_id: Uuid,
}

/// A chat message as returned by the message reads.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Message {
    /// Message identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// The sender.
    pub from_id: Uuid,
    /// The receiver.
    pub to_id: Uuid,
    /// The deal the message is about, when known.
    pub topic_id: Option<Uuid>,
    /// Message status (`moderating`, `accepted`, `rejected`, `seen`,
    /// `expired` or `archived`).
    pub status: String,
    /// Message body.
    pub message: String,
    /// Attached documents.
    pub documents: Vec<MessageDocument>,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Update timestamp.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// A message create body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MessageBody {
    /// The sender.
    pub from_id: Uuid,
    /// The receiver.
    pub to_id: Uuid,
    /// The deal the message is about, when known.
    pub topic_id: Option<Uuid>,
    /// Message body.
    pub message: String,
    /// Attached documents.
    pub documents: Option<Vec<MessageDocument>>,
}

/// A moderation body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModerateBody {
    /// The settle status (`accepted` or `rejected`).
    pub status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_round_trips() {
        let now = chrono::Utc::now();
        let message = Message {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000060").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            from_id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            to_id: Uuid::parse_str("00000000-0000-0000-0000-000000000003").unwrap(),
            topic_id: Some(Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap()),
            status: "moderating".into(),
            message: "Can we discuss the appraisal?".into(),
            documents: vec![MessageDocument {
                file: "documents/appraisal.pdf".into(),
                description: "Appraisal summary".into(),
            }],
            created_at: now,
            updated_at: now,
        };
        let json = serde_json::to_string(&message).unwrap();
        let back: Message = serde_json::from_str(&json).unwrap();
        assert_eq!(back, message);
    }
}

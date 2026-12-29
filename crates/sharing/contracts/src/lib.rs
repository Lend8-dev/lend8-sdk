// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-sharing-contracts
//!
//! Wire types for Lend8:Sharing (one-shot share links).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A share creation as returned by the share write.
///
/// The share row is one-shot: the write returns the created reference and
/// deletes the row in the same transaction that requests the notification.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Share {
    /// Share identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// The sender.
    pub sender_id: Uuid,
    /// The receiver email.
    pub receiver_email: String,
    /// The deal being shared.
    pub mortgage_id: Uuid,
    /// Optional note from the sender.
    pub note: Option<String>,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// A share create body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShareBody {
    /// The sender.
    pub sender_id: Uuid,
    /// The receiver email.
    pub receiver_email: String,
    /// The deal being shared.
    pub mortgage_id: Uuid,
    /// Optional note from the sender.
    pub note: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_round_trips() {
        let share = Share {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000050").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            sender_id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            receiver_email: "receiver@example.com".into(),
            mortgage_id: Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap(),
            note: Some("Please review".into()),
            created_at: chrono::Utc::now(),
        };
        let json = serde_json::to_string(&share).unwrap();
        let back: Share = serde_json::from_str(&json).unwrap();
        assert_eq!(back, share);
    }
}

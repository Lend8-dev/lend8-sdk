// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-amendments-contracts
//!
//! Wire types for Lend8:Amendments (deal amendment records).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A deal amendment as returned by the amendment reads.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Amendment {
    /// Amendment identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// The deal the amendment applies to.
    pub mortgage_id: Uuid,
    /// The new deal status the amendment applies.
    pub status: String,
    /// Amendment notes.
    pub notes: String,
    /// Attached document object keys.
    pub documents: Vec<String>,
    /// The date the amendment applies.
    pub applies_on: chrono::DateTime<chrono::Utc>,
    /// Who recorded the amendment.
    pub recorded_by: Uuid,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// An amendment create body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AmendmentBody {
    /// The deal the amendment applies to.
    pub mortgage_id: Uuid,
    /// The new deal status the amendment applies.
    pub status: String,
    /// Amendment notes.
    pub notes: Option<String>,
    /// Attached document object keys.
    pub documents: Option<Vec<String>>,
    /// The date the amendment applies.
    pub applies_on: Option<chrono::DateTime<chrono::Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amendment_round_trips() {
        let now = chrono::Utc::now();
        let amendment = Amendment {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000040").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            mortgage_id: Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap(),
            status: "completed".into(),
            notes: "Rate buy-down applied".into(),
            documents: vec!["documents/amend-1.pdf".into()],
            applies_on: now,
            recorded_by: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            created_at: now,
        };
        let json = serde_json::to_string(&amendment).unwrap();
        let back: Amendment = serde_json::from_str(&json).unwrap();
        assert_eq!(back, amendment);
    }
}

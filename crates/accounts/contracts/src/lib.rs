// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-accounts-contracts
//!
//! Wire types for Lend8:Accounts (persons, licences and roles).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The broker role key a person may hold.
pub const ROLE_BROKER: &str = "mtg_broker";
/// The lender role key a person may hold.
pub const ROLE_LENDER: &str = "mtg_lender";

/// A person record as returned by the person reads.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Person {
    /// Person identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// Display name.
    pub full_name: String,
    /// Contact email, normalized to lowercase on write.
    pub email: String,
    /// Phone number, when supplied.
    pub phone: Option<String>,
    /// Formatted street address, when supplied.
    pub address: Option<String>,
    /// Role keys the person holds (`mtg_broker`, `mtg_lender`).
    pub role_keys: Vec<String>,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// A licence row held by a person.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Licence {
    /// Licence identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// Person the licence belongs to.
    pub person_id: Uuid,
    /// Role the licence grants (`mtg_broker` or `mtg_lender`).
    pub role: String,
    /// Business name on the licence.
    pub business: String,
    /// Lender type, when the licence is a lender licence.
    pub lender_type: Option<String>,
    /// Licence number.
    pub licence_number: String,
    /// Business address, when supplied.
    pub address: Option<String>,
    /// Whether the licence is active.
    pub active: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn person_round_trips() {
        let person = Person {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            full_name: "Ada Example".into(),
            email: "ada@example.com".into(),
            phone: Some("555-0100".into()),
            address: Some("12 King Street, Toronto, ON".into()),
            role_keys: vec![ROLE_BROKER.into()],
            created_at: chrono::Utc::now(),
        };
        let json = serde_json::to_string(&person).unwrap();
        let back: Person = serde_json::from_str(&json).unwrap();
        assert_eq!(back, person);
    }

    #[test]
    fn licence_round_trips() {
        let licence = Licence {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000003").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            person_id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            role: ROLE_LENDER.into(),
            business: "Example Bank".into(),
            lender_type: Some("financial_institution".into()),
            licence_number: "LIC-1234".into(),
            address: None,
            active: true,
        };
        let json = serde_json::to_string(&licence).unwrap();
        let back: Licence = serde_json::from_str(&json).unwrap();
        assert_eq!(back, licence);
    }
}

// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-accounts-contracts
//!
//! Wire types for Lend8:Accounts: the full person record with its structured
//! contact blocks, registration status and counters, plus the licence rows.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The broker role key a person may hold.
pub const ROLE_BROKER: &str = "mtg_broker";
/// The lender role key a person may hold.
pub const ROLE_LENDER: &str = "mtg_lender";

/// A structured address on a person or licence.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Address {
    /// Formatted address.
    pub formatted: Option<String>,
    /// Country code or name.
    pub country: Option<String>,
    /// Province or state.
    pub province: Option<String>,
    /// Municipality.
    pub municipality: Option<String>,
    /// City.
    pub city: Option<String>,
    /// Area or neighbourhood.
    pub area: Option<String>,
    /// Street route.
    pub route: Option<String>,
    /// Street number.
    pub number: Option<String>,
    /// Unit number.
    pub unit: Option<String>,
    /// Postal code.
    pub zip: Option<String>,
    /// Latitude in decimal degrees.
    pub lat: Option<f64>,
    /// Longitude in decimal degrees.
    pub lng: Option<f64>,
}

/// One phone entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Phone {
    /// Phone type (`Cell`, `Phone`, `Landline`, `Work`, `Fax`).
    pub r#type: String,
    /// Phone number.
    pub number: String,
}

/// One social link.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Social {
    /// Link title (`Website`, `LinkedIn`, `Facebook`, `Twitter`, `Instagram`, `Blog`).
    pub title: String,
    /// Link URL.
    pub url: String,
}

/// A person record as returned by the person reads.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Person {
    /// Person identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// Display name.
    pub full_name: String,
    /// Contact email, normalized to lowercase on write.
    pub email: String,
    /// Registration status (`submitted`, `updated`, `registered`, `in_progress`,
    /// `suspended` or `deleted`).
    pub status: String,
    /// Structured address, when supplied.
    pub address: Option<Address>,
    /// Phone entries.
    pub phones: Vec<Phone>,
    /// Social links.
    pub socials: Vec<Social>,
    /// Photo object key, when supplied.
    pub photo_url: Option<String>,
    /// Role keys the person holds (`mtg_broker`, `mtg_lender`).
    pub role_keys: Vec<String>,
    /// Claim environments the person is scoped to.
    pub claim_environments: Vec<String>,
    /// Moderation flag.
    pub moderation: Option<String>,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Update timestamp.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// A licence row held by a person.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
    pub address: Option<Address>,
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
            status: "submitted".into(),
            address: Some(Address {
                formatted: Some("12 King Street, Toronto, ON".into()),
                ..Default::default()
            }),
            phones: vec![Phone { r#type: "Cell".into(), number: "555-0100".into() }],
            socials: vec![Social { title: "LinkedIn".into(), url: "https://linkedin.com/in/ada".into() }],
            photo_url: None,
            role_keys: vec![ROLE_BROKER.into()],
            claim_environments: vec!["ca_prod".into()],
            moderation: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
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
            lender_type: Some("Financial Institution".into()),
            licence_number: "LIC-1234".into(),
            address: None,
            active: true,
        };
        let json = serde_json::to_string(&licence).unwrap();
        let back: Licence = serde_json::from_str(&json).unwrap();
        assert_eq!(back, licence);
    }
}

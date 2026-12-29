// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-offers-contracts
//!
//! Wire types for Lend8:Offers (received and posted offers).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A mortgage offer as returned by the offer reads.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Offer {
    /// Offer identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// The deal the offer bids on.
    pub mortgage_id: Uuid,
    /// The lender who posted the offer.
    pub lender_id: Uuid,
    /// The broker who receives the offer.
    pub broker_id: Uuid,
    /// Offer status (`active`, `accepted`, `declined`, `expired` or
    /// `cancelled`).
    pub status: String,
    /// Term length in years.
    pub term_years: i32,
    /// Rate type (fixed or variable).
    pub rate_type: String,
    /// Payment frequency.
    pub frequency: String,
    /// Amortization length in years.
    pub amortization_years: i32,
    /// Interest rate, as a percentage.
    pub interest_rate: f64,
    /// Net rate after discount, premium and buy-down.
    pub net_rate: f64,
    /// Lender contact name.
    pub lender_contact_name: Option<String>,
    /// Lender contact email.
    pub lender_contact_email: Option<String>,
    /// Broker contact name.
    pub broker_contact_name: Option<String>,
    /// Broker contact email.
    pub broker_contact_email: Option<String>,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// An offer create body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OfferBody {
    /// The deal the offer bids on.
    pub mortgage_id: Uuid,
    /// The lender who posts the offer.
    pub lender_id: Uuid,
    /// The broker who receives the offer.
    pub broker_id: Uuid,
    /// Term length in years.
    pub term_years: i32,
    /// Rate type (fixed or variable).
    pub rate_type: String,
    /// Payment frequency.
    pub frequency: String,
    /// Amortization length in years.
    pub amortization_years: i32,
    /// Interest rate, as a percentage.
    pub interest_rate: f64,
    /// Net rate after discount, premium and buy-down.
    pub net_rate: f64,
    /// Lender contact name.
    pub lender_contact_name: Option<String>,
    /// Lender contact email.
    pub lender_contact_email: Option<String>,
    /// Broker contact name.
    pub broker_contact_name: Option<String>,
    /// Broker contact email.
    pub broker_contact_email: Option<String>,
}

/// A settle body: move every active offer on a deal to a terminal status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SettleBody {
    /// The deal whose offers settle.
    pub mortgage_id: Uuid,
    /// The terminal status (`declined` or `cancelled`).
    pub status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_round_trips() {
        let offer = Offer {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000020").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            mortgage_id: Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap(),
            lender_id: Uuid::parse_str("00000000-0000-0000-0000-000000000003").unwrap(),
            broker_id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            status: "active".into(),
            term_years: 5,
            rate_type: "fixed".into(),
            frequency: "monthly".into(),
            amortization_years: 25,
            interest_rate: 4.5,
            net_rate: 4.25,
            lender_contact_name: Some("Lender Contact".into()),
            lender_contact_email: Some("lender@example.com".into()),
            broker_contact_name: Some("Broker Contact".into()),
            broker_contact_email: Some("broker@example.com".into()),
            created_at: chrono::Utc::now(),
        };
        let json = serde_json::to_string(&offer).unwrap();
        let back: Offer = serde_json::from_str(&json).unwrap();
        assert_eq!(back, offer);
    }

    #[test]
    fn settle_body_round_trips() {
        let body = SettleBody {
            mortgage_id: Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap(),
            status: "declined".into(),
        };
        let json = serde_json::to_string(&body).unwrap();
        let back: SettleBody = serde_json::from_str(&json).unwrap();
        assert_eq!(back, body);
    }
}

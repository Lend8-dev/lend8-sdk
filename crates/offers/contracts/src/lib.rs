// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-offers-contracts
//!
//! Wire types for Lend8:Offers: the full offer (contacts, references, rate
//! composition, types), the posted and received collections and status
//! settlement.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One contact block on an offer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Contact {
    /// Contact name.
    pub name: Option<String>,
    /// Contact business.
    pub business: Option<String>,
    /// Contact email.
    pub email: Option<String>,
    /// Contact phone.
    pub phone: Option<String>,
}

/// The broker and lender contacts on an offer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Contacts {
    /// Broker contact.
    pub broker: Contact,
    /// Lender contact.
    pub lender: Contact,
}

/// The references an offer carries.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct References {
    /// The deal the offer bids on.
    pub mortgage_id: Uuid,
    /// The lender who posted the offer.
    pub lender_id: Uuid,
    /// The broker who receives the offer.
    pub broker_id: Uuid,
}

/// The rate composition of an offer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Rates {
    /// Interest rate.
    pub interest: Option<f64>,
    /// Discount.
    pub discount: Option<f64>,
    /// Premium.
    pub premium: Option<f64>,
    /// Buy-down.
    pub buy_down: Option<f64>,
    /// Net rate.
    pub net: Option<f64>,
    /// Variable-to-prime component.
    pub variable_to_prime: Option<f64>,
    /// Lender percentage.
    pub lender_percentage: Option<f64>,
    /// Lender amount.
    pub lender_amount: Option<f64>,
}

/// The term and rate typing of an offer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Types {
    /// Term length.
    pub term: Option<f64>,
    /// Term type (`Fixed` or `Variable`).
    pub term_type: Option<String>,
    /// Rate type (`Open`, `Closed` or `Convertible`).
    pub rate_type: Option<String>,
    /// Payment frequency.
    pub frequency: Option<String>,
    /// Compounding period.
    pub compounded_period: Option<String>,
    /// Amortization in years.
    pub amortization: Option<i32>,
}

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
    /// Broker and lender contacts.
    pub contacts: Contacts,
    /// Rate composition.
    pub rates: Rates,
    /// Term and rate typing.
    pub types: Types,
    /// Offer notes.
    pub notes: String,
    /// When the offer stops being active.
    pub stop_on: Option<chrono::DateTime<chrono::Utc>>,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Update timestamp.
    pub updated_at: chrono::DateTime<chrono::Utc>,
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
    /// Broker and lender contacts.
    pub contacts: Option<Contacts>,
    /// Rate composition.
    pub rates: Option<Rates>,
    /// Term and rate typing.
    pub types: Option<Types>,
    /// Offer notes.
    pub notes: Option<String>,
    /// When the offer stops being active.
    pub stop_on: Option<chrono::DateTime<chrono::Utc>>,
}

/// An offer status change body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StatusBody {
    /// The next offer status.
    pub status: String,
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
            contacts: Contacts {
                broker: Contact {
                    name: Some("Broker Contact".into()),
                    email: Some("broker@example.com".into()),
                    ..Default::default()
                },
                lender: Contact {
                    name: Some("Lender Contact".into()),
                    email: Some("lender@example.com".into()),
                    ..Default::default()
                },
            },
            rates: Rates {
                interest: Some(4.5),
                net: Some(4.25),
                ..Default::default()
            },
            types: Types {
                term: Some(5.0),
                term_type: Some("Fixed".into()),
                rate_type: Some("Closed".into()),
                frequency: Some("Monthly".into()),
                compounded_period: Some("Semi Annually".into()),
                amortization: Some(25),
            },
            notes: "Best rate for the borrower".into(),
            stop_on: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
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

// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-mortgages-contracts
//!
//! Wire types for Lend8:Mortgages (deals and the lifecycle).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A mortgage deal as returned by the deal reads.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Mortgage {
    /// Deal identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// The broker who owns the deal.
    pub broker_id: Uuid,
    /// Lifecycle status (`draft`, `posted`, `active`, `completed`, `declined`,
    /// `expired` or `cancelled`).
    pub status: String,
    /// Closing date; a posted deal past this date expires.
    pub closing_date: chrono::DateTime<chrono::Utc>,
    /// Requested mortgage amount.
    pub amount: f64,
    /// Requested loan-to-value ratio, as a percentage.
    pub ltv: f64,
    /// Property province code.
    pub province: String,
    /// Property municipality.
    pub municipality: String,
    /// Applicant credit score summary.
    pub credit_score: Option<f64>,
    /// Applicant yearly income summary.
    pub income_yearly: Option<f64>,
    /// Applicant gross debt service ratio summary.
    pub gds: Option<f64>,
    /// Applicant total debt service ratio summary.
    pub tds: Option<f64>,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// A deal create body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MortgageBody {
    /// The broker who owns the deal.
    pub broker_id: Uuid,
    /// Closing date.
    pub closing_date: chrono::DateTime<chrono::Utc>,
    /// Requested mortgage amount.
    pub amount: f64,
    /// Requested loan-to-value ratio, as a percentage.
    pub ltv: f64,
    /// Property province code.
    pub province: String,
    /// Property municipality.
    pub municipality: String,
    /// Applicant credit score summary.
    pub credit_score: Option<f64>,
    /// Applicant yearly income summary.
    pub income_yearly: Option<f64>,
    /// Applicant gross debt service ratio summary.
    pub gds: Option<f64>,
    /// Applicant total debt service ratio summary.
    pub tds: Option<f64>,
}

/// A status change body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StatusBody {
    /// The next lifecycle status.
    pub status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mortgage_round_trips() {
        let now = chrono::Utc::now();
        let mortgage = Mortgage {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            broker_id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            status: "draft".into(),
            closing_date: now,
            amount: 500_000.0,
            ltv: 80.0,
            province: "ON".into(),
            municipality: "Toronto".into(),
            credit_score: Some(720.0),
            income_yearly: Some(120_000.0),
            gds: Some(35.0),
            tds: Some(42.0),
            created_at: now,
        };
        let json = serde_json::to_string(&mortgage).unwrap();
        let back: Mortgage = serde_json::from_str(&json).unwrap();
        assert_eq!(back, mortgage);
    }

    #[test]
    fn status_body_round_trips() {
        let body = StatusBody { status: "posted".into() };
        let json = serde_json::to_string(&body).unwrap();
        let back: StatusBody = serde_json::from_str(&json).unwrap();
        assert_eq!(back, body);
    }
}

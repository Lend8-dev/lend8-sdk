// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-criteria-contracts
//!
//! Wire types for Lend8:Criteria (lender criteria boxes and the deal match).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// An inclusive numeric range on a criterion.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Range {
    /// Lower bound, inclusive.
    pub min: Option<f64>,
    /// Upper bound, inclusive.
    pub max: Option<f64>,
}

/// A lender criterion as returned by the criterion reads.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Criterion {
    /// Criterion identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// The lender who owns the criterion.
    pub lender_id: Uuid,
    /// Criterion display name.
    pub name: String,
    /// Whether the criterion is active.
    pub active: bool,
    /// Minimum applicant credit score.
    pub credit_score_min: Option<f64>,
    /// Maximum applicant credit score.
    pub credit_score_max: Option<f64>,
    /// Minimum applicant yearly income.
    pub income_yearly_min: Option<f64>,
    /// Maximum applicant yearly income.
    pub income_yearly_max: Option<f64>,
    /// Minimum GDS ratio.
    pub gds_min: Option<f64>,
    /// Maximum GDS ratio.
    pub gds_max: Option<f64>,
    /// Minimum TDS ratio.
    pub tds_min: Option<f64>,
    /// Maximum TDS ratio.
    pub tds_max: Option<f64>,
    /// Minimum property value.
    pub property_value_min: Option<f64>,
    /// Maximum property value.
    pub property_value_max: Option<f64>,
    /// Minimum requested amount.
    pub amount_min: Option<f64>,
    /// Maximum requested amount.
    pub amount_max: Option<f64>,
    /// Minimum loan-to-value ratio.
    pub ltv_min: Option<f64>,
    /// Maximum loan-to-value ratio.
    pub ltv_max: Option<f64>,
    /// Allowed property types; empty means unconstrained.
    pub property_types: Vec<String>,
    /// Allowed purposes; empty means unconstrained.
    pub purposes: Vec<String>,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Update timestamp.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// A criterion save body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CriterionBody {
    /// The lender who owns the criterion.
    pub lender_id: Uuid,
    /// Criterion display name.
    pub name: String,
    /// Whether the criterion is active.
    pub active: Option<bool>,
    /// Minimum applicant credit score.
    pub credit_score_min: Option<f64>,
    /// Maximum applicant credit score.
    pub credit_score_max: Option<f64>,
    /// Minimum applicant yearly income.
    pub income_yearly_min: Option<f64>,
    /// Maximum applicant yearly income.
    pub income_yearly_max: Option<f64>,
    /// Minimum GDS ratio.
    pub gds_min: Option<f64>,
    /// Maximum GDS ratio.
    pub gds_max: Option<f64>,
    /// Minimum TDS ratio.
    pub tds_min: Option<f64>,
    /// Maximum TDS ratio.
    pub tds_max: Option<f64>,
    /// Minimum property value.
    pub property_value_min: Option<f64>,
    /// Maximum property value.
    pub property_value_max: Option<f64>,
    /// Minimum requested amount.
    pub amount_min: Option<f64>,
    /// Maximum requested amount.
    pub amount_max: Option<f64>,
    /// Minimum loan-to-value ratio.
    pub ltv_min: Option<f64>,
    /// Maximum loan-to-value ratio.
    pub ltv_max: Option<f64>,
    /// Allowed property types; empty means unconstrained.
    pub property_types: Option<Vec<String>>,
    /// Allowed purposes; empty means unconstrained.
    pub purposes: Option<Vec<String>>,
}

/// A match evaluation request: the deal summary to score.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MatchBody {
    /// The deal being scored.
    pub mortgage_id: Uuid,
    /// Applicant credit score summary.
    pub credit_score: Option<f64>,
    /// Applicant yearly income summary.
    pub income_yearly: Option<f64>,
    /// Applicant GDS ratio summary.
    pub gds: Option<f64>,
    /// Applicant TDS ratio summary.
    pub tds: Option<f64>,
    /// Property value.
    pub property_value: Option<f64>,
    /// Requested mortgage amount.
    pub amount: f64,
    /// Requested loan-to-value ratio.
    pub ltv: f64,
    /// Property type.
    pub property_type: Option<String>,
    /// Loan purpose.
    pub purpose: Option<String>,
}

/// A match result: one criterion that matched a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MatchResult {
    /// Criterion identifier.
    pub criterion_id: Uuid,
    /// Number of satisfied non-empty dimensions.
    pub score: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn criterion_round_trips() {
        let now = chrono::Utc::now();
        let criterion = Criterion {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000030").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            lender_id: Uuid::parse_str("00000000-0000-0000-0000-000000000003").unwrap(),
            name: "Prime five-year".into(),
            active: true,
            credit_score_min: Some(680.0),
            credit_score_max: Some(900.0),
            income_yearly_min: Some(60_000.0),
            income_yearly_max: None,
            gds_min: None,
            gds_max: Some(40.0),
            tds_min: None,
            tds_max: Some(44.0),
            property_value_min: Some(100_000.0),
            property_value_max: None,
            amount_min: None,
            amount_max: Some(1_000_000.0),
            ltv_min: None,
            ltv_max: Some(80.0),
            property_types: vec!["detached".into(), "semi_detached".into()],
            purposes: vec!["purchase".into()],
            created_at: now,
            updated_at: now,
        };
        let json = serde_json::to_string(&criterion).unwrap();
        let back: Criterion = serde_json::from_str(&json).unwrap();
        assert_eq!(back, criterion);
    }

    #[test]
    fn match_result_round_trips() {
        let result = MatchResult {
            criterion_id: Uuid::parse_str("00000000-0000-0000-0000-000000000030").unwrap(),
            score: 4,
        };
        let json = serde_json::to_string(&result).unwrap();
        let back: MatchResult = serde_json::from_str(&json).unwrap();
        assert_eq!(back, result);
    }
}

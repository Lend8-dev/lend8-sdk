// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-criteria-contracts
//!
//! Wire types for Lend8:Criteria: the full lender criterion (applicant,
//! property and financing range and enum boxes, platform environments) and the
//! partial-credit match result.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A numeric range on a criterion.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub struct NumericRange {
    /// Lower bound.
    pub min: Option<f64>,
    /// Upper bound.
    pub max: Option<f64>,
}

/// The applicant block of a criterion.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CriterionApplicant {
    /// Allowed residency statuses; empty means unconstrained.
    pub residency_status: Vec<String>,
    /// Allowed income types; empty means unconstrained.
    pub income_type: Vec<String>,
    /// Yearly income range.
    pub income_yearly: NumericRange,
    /// Credit score range.
    pub credit_score: NumericRange,
    /// GDS range.
    pub gds: NumericRange,
    /// TDS range.
    pub tds: NumericRange,
}

/// The property block of a criterion.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CriterionProperty {
    /// Allowed address fragments; empty means unconstrained.
    pub address: Vec<String>,
    /// Allowed property types; empty means unconstrained.
    pub r#type: Vec<String>,
    /// Property value range.
    pub value: NumericRange,
    /// Allowed property usages; empty means unconstrained.
    pub property_usage: Vec<String>,
    /// Allowed property features; empty means unconstrained.
    pub features: Vec<String>,
    /// Living space range.
    pub living_space: NumericRange,
    /// Lot size range.
    pub lot_size: NumericRange,
}

/// The requested-mortgage block of a criterion.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CriterionRequestedMortgage {
    /// Allowed deal types; empty means unconstrained.
    pub r#type: Vec<String>,
    /// Allowed purposes; empty means unconstrained.
    pub purpose: Vec<String>,
    /// Allowed charge positions; empty means unconstrained.
    pub mortgage_charge: Vec<String>,
    /// Allowed charge types; empty means unconstrained.
    pub mortgage_charge_type: Vec<String>,
    /// Allowed collateral-charge flags; empty means unconstrained.
    pub collateral_charge: Vec<String>,
    /// Amount range.
    pub amount: NumericRange,
    /// LTV range.
    pub ltv: NumericRange,
}

/// The financing block of a criterion.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CriterionFinancing {
    /// Requested mortgage constraints.
    pub requested_mortgage: CriterionRequestedMortgage,
}

/// The platform block of a criterion.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CriterionPlatform {
    /// Environments the criterion applies to.
    pub environments: Vec<String>,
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
    /// Applicant constraints.
    pub applicant: CriterionApplicant,
    /// Property constraints.
    pub property: CriterionProperty,
    /// Financing constraints.
    pub financing: CriterionFinancing,
    /// Platform constraints.
    pub platform: CriterionPlatform,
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
    /// Applicant constraints.
    pub applicant: Option<CriterionApplicant>,
    /// Property constraints.
    pub property: Option<CriterionProperty>,
    /// Financing constraints.
    pub financing: Option<CriterionFinancing>,
    /// Platform constraints.
    pub platform: Option<CriterionPlatform>,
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
    /// Applicant residency status.
    pub residency_status: Option<String>,
    /// Applicant income type.
    pub income_type: Option<String>,
    /// Property value.
    pub property_value: Option<f64>,
    /// Property type.
    pub property_type: Option<String>,
    /// Property usage.
    pub property_usage: Option<String>,
    /// Property features.
    pub property_features: Vec<String>,
    /// Living space.
    pub living_space: Option<f64>,
    /// Lot size.
    pub lot_size: Option<f64>,
    /// Requested mortgage amount.
    pub amount: f64,
    /// Requested loan-to-value ratio.
    pub ltv: f64,
    /// Requested purpose.
    pub purpose: Option<String>,
    /// Requested charge position.
    pub mortgage_charge: Option<String>,
    /// Requested charge type.
    pub mortgage_charge_type: Option<String>,
    /// Collateral charge flag.
    pub collateral_charge: Option<bool>,
    /// Deal environment.
    pub environment: Option<String>,
}

/// A match result: one criterion that matched a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MatchResult {
    /// Criterion identifier.
    pub criterion_id: Uuid,
    /// Match ratio in `(0, 1]`, rounded to six decimals.
    pub score: f64,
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
            applicant: CriterionApplicant {
                credit_score: NumericRange { min: Some(680.0), max: Some(900.0) },
                income_yearly: NumericRange { min: Some(60_000.0), max: None },
                ..Default::default()
            },
            property: CriterionProperty {
                r#type: vec!["Detached".into()],
                value: NumericRange { min: Some(100_000.0), max: None },
                ..Default::default()
            },
            financing: CriterionFinancing {
                requested_mortgage: CriterionRequestedMortgage {
                    purpose: vec!["Purchase".into()],
                    amount: NumericRange { min: None, max: Some(1_000_000.0) },
                    ltv: NumericRange { min: None, max: Some(80.0) },
                    ..Default::default()
                },
            },
            platform: CriterionPlatform {
                environments: vec!["ca_prod".into()],
            },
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
            score: 0.75,
        };
        let json = serde_json::to_string(&result).unwrap();
        let back: MatchResult = serde_json::from_str(&json).unwrap();
        assert_eq!(back, result);
    }
}

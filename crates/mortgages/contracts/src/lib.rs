// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-mortgages-contracts
//!
//! Wire types for Lend8:Mortgages: the full deal model (applicant, property,
//! financing), documents and the lifecycle status.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A structured address on a deal or applicant.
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

/// One applicant on a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Applicant {
    /// Applicant name.
    pub name: Option<String>,
    /// Applicant address.
    pub address: Option<Address>,
    /// Applicant email.
    pub email: Option<String>,
    /// Credit score.
    pub credit_score: Option<f64>,
    /// Credit score source.
    pub credit_score_source: Option<String>,
    /// Income type.
    pub income_type: Option<String>,
    /// Yearly income.
    pub income_yearly: Option<f64>,
    /// Residency status.
    pub residency_status: Option<String>,
    /// Gross debt service ratio.
    pub gds: Option<f64>,
    /// Total debt service ratio.
    pub tds: Option<f64>,
}

/// One asset on a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Asset {
    /// Asset type.
    pub r#type: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Value.
    pub value: Option<f64>,
}

/// One liability on a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Liability {
    /// Liability type.
    pub r#type: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Value.
    pub value: Option<f64>,
    /// Balance.
    pub balance: Option<f64>,
    /// Monthly payment.
    pub monthly_payment: Option<f64>,
    /// Payoff source (`From Proceeds` or `Other`).
    pub payoff: Option<String>,
}

/// One other income entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct OtherIncome {
    /// Income type.
    pub r#type: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Period.
    pub period: Option<String>,
    /// Value.
    pub value: Option<f64>,
}

/// One existing mortgage on a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ExistingMortgage {
    /// Lender name.
    pub lender: Option<String>,
    /// Outstanding amount.
    pub amount: Option<f64>,
    /// Rate.
    pub rate: Option<f64>,
    /// Loan-to-value ratio.
    pub ltv: Option<f64>,
    /// Whether repaid from loan proceeds.
    pub repaid_from_loan: Option<String>,
}

/// One down payment entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct DownPayment {
    /// Source.
    pub source: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Amount.
    pub amount: Option<f64>,
}

/// Deal property expenses.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct PropertyExpenses {
    /// Annual tax.
    pub annual_tax: Option<f64>,
    /// Insurance.
    pub insurance: Option<f64>,
    /// Condo fee.
    pub condo_fee: Option<f64>,
    /// Heating cost.
    pub heating_cost: Option<f64>,
    /// Hydro cost.
    pub hydro_cost: Option<f64>,
    /// Repairs.
    pub repairs: Option<f64>,
    /// Management expenses.
    pub mgmt_expenses: Option<f64>,
}

/// The property record on a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Property {
    /// Property address.
    pub address: Option<Address>,
    /// Photo object keys.
    pub property_images: Vec<String>,
    /// Property type.
    pub r#type: Option<String>,
    /// Living space in square feet.
    pub living_space: Option<f64>,
    /// Lot size in square feet.
    pub lot_size: Option<f64>,
    /// Property features.
    pub features: Vec<String>,
    /// Property usage.
    pub property_usage: Option<String>,
    /// Monthly rental income.
    pub monthly_rental_income: Option<f64>,
    /// Number of rental units.
    pub rental_units_number: Option<i32>,
    /// Property value.
    pub value: Option<f64>,
    /// How the value was determined.
    pub value_determined: Option<String>,
    /// Property expenses.
    pub expenses: Option<PropertyExpenses>,
}

/// The rate composition of a deal's requested mortgage.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Rates {
    /// Interest rate, as a percentage.
    pub interest: Option<f64>,
    /// Discount, as a percentage.
    pub discount: Option<f64>,
    /// Premium, as a percentage.
    pub premium: Option<f64>,
    /// Buy-down, as a percentage.
    pub buy_down: Option<f64>,
    /// Net rate, as a percentage.
    pub net: Option<f64>,
    /// Variable-to-prime component, as a percentage.
    pub variable_to_prime: Option<f64>,
    /// Lender percentage.
    pub lender_percentage: Option<f64>,
    /// Lender amount.
    pub lender_amount: Option<f64>,
}

/// The term and rate typing of a requested mortgage.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct MortgageTypes {
    /// Term length, in years or a month fraction.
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

/// Mortgage insurance on a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct MortgageInsurance {
    /// Whether insured.
    pub insured: Option<String>,
    /// Whether included in the mortgage.
    pub included_in_mortgage: Option<String>,
    /// LOC repayment type.
    pub loc_repayment_type: Option<String>,
    /// Premium rate override flag.
    pub premium_rate_override: Option<String>,
    /// Premium rate, as a percentage.
    pub premium_rate: Option<f64>,
    /// Mortgage insurance premium.
    pub mtg_insurance_premium: Option<f64>,
}

/// The requested mortgage on a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct RequestedMortgage {
    /// Deal type.
    pub r#type: Option<String>,
    /// Loan purpose.
    pub purpose: Option<String>,
    /// Requested amount.
    pub amount: Option<f64>,
    /// Charge position (1, 2 or 3).
    pub mortgage_charge: Option<i32>,
    /// Charge type.
    pub mortgage_charge_type: Option<String>,
    /// Whether a collateral charge is requested.
    pub collateral_charge: Option<bool>,
    /// Closing date.
    pub closing_date: Option<chrono::DateTime<chrono::Utc>>,
    /// Loan-to-value ratio.
    pub ltv: Option<f64>,
    /// Term and rate typing.
    pub types: Option<MortgageTypes>,
    /// Rate composition.
    pub rates: Option<Rates>,
    /// Mortgage insurance.
    pub insurance: Option<MortgageInsurance>,
}

/// The applicant block on a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Applicants {
    /// Applicants.
    pub applicants: Vec<Applicant>,
    /// Assets.
    pub assets: Vec<Asset>,
    /// Liabilities.
    pub liabilities: Vec<Liability>,
    /// Other income.
    pub other_income: Vec<OtherIncome>,
    /// Other properties.
    pub other_properties: Vec<Property>,
}

/// The financing block on a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Financing {
    /// Requested mortgage.
    pub requested_mortgage: Option<RequestedMortgage>,
    /// Down payments.
    pub down_payments: Vec<DownPayment>,
    /// Existing mortgages.
    pub existing_mortgages: Vec<ExistingMortgage>,
}

/// One document attached to a deal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Document {
    /// Object key or URL.
    pub file: String,
    /// Document type.
    pub doc_type: String,
}

/// A mortgage deal as returned by the deal reads.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Mortgage {
    /// Deal identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// The broker who owns the deal.
    pub broker_id: Uuid,
    /// The broker's brokerage.
    pub brokerage: Option<String>,
    /// Lifecycle status.
    pub status: String,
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
    /// Applicant summaries.
    pub applicants: Applicants,
    /// Property record.
    pub property: Property,
    /// Financing record.
    pub financing: Financing,
    /// Documents.
    pub documents: Vec<Document>,
    /// Deal notes.
    pub notes: String,
    /// Offer count.
    pub offer_count: i64,
    /// Match count.
    pub match_count: i64,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Update timestamp.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// A deal create body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MortgageBody {
    /// The broker who owns the deal.
    pub broker_id: Uuid,
    /// The broker's brokerage.
    pub brokerage: Option<String>,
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
    /// Applicant summaries.
    pub applicants: Option<Applicants>,
    /// Property record.
    pub property: Option<Property>,
    /// Financing record.
    pub financing: Option<Financing>,
    /// Documents.
    pub documents: Option<Vec<Document>>,
    /// Deal notes.
    pub notes: Option<String>,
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
            brokerage: Some("Example Brokerage".into()),
            status: "draft".into(),
            closing_date: now,
            amount: 500_000.0,
            ltv: 80.0,
            province: "ON".into(),
            municipality: "Toronto".into(),
            applicants: Applicants {
                applicants: vec![Applicant {
                    name: Some("Ada Example".into()),
                    credit_score: Some(720.0),
                    income_yearly: Some(120_000.0),
                    gds: Some(35.0),
                    tds: Some(42.0),
                    ..Default::default()
                }],
                ..Default::default()
            },
            property: Property {
                r#type: Some("Detached".into()),
                value: Some(625_000.0),
                ..Default::default()
            },
            financing: Financing {
                requested_mortgage: Some(RequestedMortgage {
                    purpose: Some("Purchase".into()),
                    amount: Some(500_000.0),
                    ltv: Some(80.0),
                    ..Default::default()
                }),
                down_payments: vec![DownPayment {
                    source: Some("Personal Savings".into()),
                    amount: Some(125_000.0),
                    ..Default::default()
                }],
                ..Default::default()
            },
            documents: vec![Document {
                file: "documents/deal-1.pdf".into(),
                doc_type: "Mortgage Application".into(),
            }],
            notes: "Applicant has strong credit".into(),
            offer_count: 0,
            match_count: 0,
            created_at: now,
            updated_at: now,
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

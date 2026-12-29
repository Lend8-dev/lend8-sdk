// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8-wire
//!
//! Shared normalization rules used by every Lend8 service: the email key a
//! person record is unique on, the inclusive range evaluation a lender
//! criterion uses, and the lifecycle status vocabulary.
//!
//! Keeping these pure functions in one crate means the accounts service, the
//! criteria service and the mortgages service cannot drift apart on how an
//! email, a numeric range or a lifecycle status is interpreted. See
//! `lend8/DESIGN.md` §3 and
//! `lend8/design/lend8-mortgage-lifecycle-design.md` §2.

use sha2::{Digest, Sha256};

/// Trim and lowercase an email address.
///
/// The person record is keyed by this value, so "Ada@Example.com" and
/// "ada@example.com " resolve to one person.
#[must_use]
pub fn normalize_email(input: &str) -> String {
    input.trim().to_ascii_lowercase()
}

/// Reduce an email address to a stable digest key.
///
/// The digest is the SHA-256 of the normalized email text. Callers that store
/// a key column rather than the address store this digest.
#[must_use]
pub fn email_key(input: &str) -> String {
    let normalized = normalize_email(input);
    let mut hasher = Sha256::new();
    hasher.update(normalized.as_bytes());
    hex::encode(hasher.finalize())
}

/// Validate an email address conservatively.
///
/// One `@`, a non-empty local part, a domain with a dot, and no whitespace.
#[must_use]
pub fn is_valid_email(input: &str) -> bool {
    let email = input.trim();
    if email.is_empty() || email.contains(char::is_whitespace) {
        return false;
    }
    let mut parts = email.split('@');
    let local = parts.next().unwrap_or("");
    let domain = match parts.next() {
        Some(domain) => domain,
        None => return false,
    };
    if parts.next().is_some() {
        return false;
    }
    !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

/// An inclusive numeric range used by a lender criterion.
///
/// Both bounds are optional; an absent bound is unconstrained on that side.
/// A range where both bounds are present requires `min <= max`; a range that
/// violates that rule is refused by [`NumericRange::is_well_formed`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumericRange {
    /// Lower bound, inclusive.
    pub min: Option<f64>,
    /// Upper bound, inclusive.
    pub max: Option<f64>,
}

impl NumericRange {
    /// Whether the range is well formed (`min <= max` when both are present).
    #[must_use]
    pub fn is_well_formed(&self) -> bool {
        match (self.min, self.max) {
            (Some(min), Some(max)) => min <= max,
            _ => true,
        }
    }

    /// Whether the range is empty (both bounds absent).
    ///
    /// An empty range is unconstrained and matches no dimension in a match
    /// score.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.min.is_none() && self.max.is_none()
    }

    /// Whether a value falls inside the range, inclusive on both bounds.
    ///
    /// An empty range returns `true` (unconstrained); a malformed range
    /// returns `false`.
    #[must_use]
    pub fn contains(&self, value: f64) -> bool {
        if !self.is_well_formed() {
            return false;
        }
        let above_min = match self.min {
            Some(min) => value >= min,
            None => true,
        };
        let below_max = match self.max {
            Some(max) => value <= max,
            None => true,
        };
        above_min && below_max
    }

    /// Score a value against the range, mirroring the legacy rule set.
    ///
    /// `None` (no value supplied) earns partial credit `0.5`. A value inside
    /// the range earns `1.0`. A value below the minimum earns `value / min`;
    /// a value above the maximum earns `max / value`. A malformed range scores
    /// `0.0`.
    #[must_use]
    pub fn score(&self, value: Option<f64>) -> f64 {
        if !self.is_well_formed() {
            return 0.0;
        }
        if self.is_empty() {
            return 1.0;
        }
        let Some(value) = value else {
            return 0.5;
        };
        if self.contains(value) {
            return 1.0;
        }
        if let Some(min) = self.min {
            if value < min && min > 0.0 {
                return (value / min).clamp(0.0, 1.0);
            }
        }
        if let Some(max) = self.max {
            if value > max && value > 0.0 {
                return (max / value).clamp(0.0, 1.0);
            }
        }
        0.0
    }
}

/// The lifecycle status of a mortgage deal.
///
/// The status moves from [`LifecycleStatus::Draft`] to
/// [`LifecycleStatus::Posted`], then to [`LifecycleStatus::Active`] and a
/// terminal status. A terminal status is final.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleStatus {
    /// A private draft; not matched against criteria.
    Draft,
    /// Posted to the marketplace and matched against criteria.
    Posted,
    /// Matched and under offer consideration.
    Active,
    /// Funding complete (terminal).
    Completed,
    /// Declined or failed (terminal).
    Declined,
    /// The closing date passed (terminal).
    Expired,
    /// Cancelled by the borrower (terminal).
    Cancelled,
}

impl LifecycleStatus {
    /// The wire value as stored and sent.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Posted => "posted",
            Self::Active => "active",
            Self::Completed => "completed",
            Self::Declined => "declined",
            Self::Expired => "expired",
            Self::Cancelled => "cancelled",
        }
    }

    /// Parse a stored value back into the enum, or `None` for an unknown
    /// status.
    #[must_use]
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(Self::Draft),
            "posted" => Some(Self::Posted),
            "active" => Some(Self::Active),
            "completed" => Some(Self::Completed),
            "declined" => Some(Self::Declined),
            "expired" => Some(Self::Expired),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// Whether the status is terminal (`completed`, `declined`, `expired` or
    /// `cancelled`).
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Declined | Self::Expired | Self::Cancelled
        )
    }

    /// Whether a transition from this status to `next` is allowed.
    ///
    /// The matrix is: `draft` -> `posted`; `posted` -> `active`, `expired`,
    /// `declined` or `cancelled`; `active` -> `completed`, `declined` or
    /// `cancelled`. A terminal status allows no transition.
    #[must_use]
    pub fn can_transition_to(self, next: Self) -> bool {
        if self.is_terminal() {
            return false;
        }
        match self {
            Self::Draft => next == Self::Posted,
            Self::Posted => matches!(
                next,
                Self::Active | Self::Expired | Self::Declined | Self::Cancelled
            ),
            Self::Active => matches!(
                next,
                Self::Completed | Self::Declined | Self::Cancelled
            ),
            _ => false,
        }
    }
}

/// The status of a mortgage offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferStatus {
    /// The offer is live.
    Active,
    /// The broker accepted the offer.
    Accepted,
    /// The offer was declined.
    Declined,
    /// The offer expired.
    Expired,
    /// The offer was cancelled.
    Cancelled,
}

impl OfferStatus {
    /// The wire value as stored and sent.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Accepted => "accepted",
            Self::Declined => "declined",
            Self::Expired => "expired",
            Self::Cancelled => "cancelled",
        }
    }

    /// Parse a stored value back into the enum, or `None` for an unknown
    /// status.
    #[must_use]
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "active" => Some(Self::Active),
            "accepted" => Some(Self::Accepted),
            "declined" => Some(Self::Declined),
            "expired" => Some(Self::Expired),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// Whether the offer status is final.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        !matches!(self, Self::Active)
    }
}

/// The status of a chat message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageStatus {
    /// Waiting for a moderator.
    Moderating,
    /// Accepted by a moderator.
    Accepted,
    /// Rejected by a moderator.
    Rejected,
    /// Seen by the receiver.
    Seen,
    /// Expired.
    Expired,
    /// Archived.
    Archived,
}

impl MessageStatus {
    /// The wire value as stored and sent.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Moderating => "moderating",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
            Self::Seen => "seen",
            Self::Expired => "expired",
            Self::Archived => "archived",
        }
    }

    /// Parse a stored value back into the enum, or `None` for an unknown
    /// status.
    #[must_use]
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "moderating" => Some(Self::Moderating),
            "accepted" => Some(Self::Accepted),
            "rejected" => Some(Self::Rejected),
            "seen" => Some(Self::Seen),
            "expired" => Some(Self::Expired),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }
}

/// The registration status of a person record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationStatus {
    /// The application was submitted.
    Submitted,
    /// The application was updated after submission.
    Updated,
    /// The application was verified and the person is registered.
    Registered,
    /// Review is in progress.
    InProgress,
    /// The person is suspended.
    Suspended,
    /// The person was deleted.
    Deleted,
}

impl RegistrationStatus {
    /// The wire value as stored and sent.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Submitted => "submitted",
            Self::Updated => "updated",
            Self::Registered => "registered",
            Self::InProgress => "in_progress",
            Self::Suspended => "suspended",
            Self::Deleted => "deleted",
        }
    }

    /// Parse a stored value back into the enum, or `None` for an unknown
    /// status.
    #[must_use]
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "submitted" => Some(Self::Submitted),
            "updated" => Some(Self::Updated),
            "registered" => Some(Self::Registered),
            "in_progress" => Some(Self::InProgress),
            "suspended" => Some(Self::Suspended),
            "deleted" => Some(Self::Deleted),
            _ => None,
        }
    }
}

/// The marketplace enum vocabularies a form may reference.
///
/// Each entry is the wire value as the legacy marketplace stored it; a
/// validation helper checks a submitted value against the vocabulary.
pub const CITIZENSHIP: &[&str] = &["Citizen", "Permanent Resident", "Non-Resident"];
/// Credit score sources.
pub const CREDIT_SCORE_SOURCES: &[&str] = &["Equifax", "TransUnion", "Opta", "Client Provided"];
/// Applicant income types.
pub const INCOME_TYPES: &[&str] = &[
    "Salary",
    "Hourly (Full-Time)",
    "Hourly (Part-Time)",
    "Self-Employed (less than 2 years)",
    "Self-Employed (greater than 2 years)",
    "Investment Income",
    "Pension Income",
    "Other",
];
/// Loan purposes.
pub const LOAN_PURPOSES: &[&str] = &[
    "Debt Consolidation",
    "Purchase",
    "Investment",
    "Home Improvements (Minor)",
    "Home Renovation/Construction (Major)",
    "CRA Arrears",
    "Mortgage Arrears",
    "Other",
];
/// Property types.
pub const PROPERTY_TYPES: &[&str] = &[
    "Apartment Low-Rise",
    "Apartment High-Rise",
    "Condo High-Rise",
    "Condo Low-Rise",
    "Detached",
    "Semi-Detached",
    "Mobile/Modular Home",
];
/// Property value determinations.
pub const PROPERTY_VALUE_TYPES: &[&str] = &["Appraisal", "Valuation Report", "Purchase", "Estimate"];
/// Property usage types.
pub const PROPERTY_USAGE_TYPES: &[&str] = &[
    "Owner-Occupied",
    "Owner-Occupied & Rental",
    "Rental",
    "2nd Home",
];
/// Property features.
pub const PROPERTY_FEATURES: &[&str] = &["Rural", "Well Water", "Septic Sewer"];
/// Mortgage deal types.
pub const MORTGAGE_DEAL_TYPES: &[&str] = &["Finance", "Refinance", "Switch"];
/// Mortgage charge types.
pub const MORTGAGE_CHARGE_TYPE_TYPES: &[&str] =
    &["HELOC", "Chattel", "Reverse Mortgage", "Rent-to-Own"];
/// Asset sources.
pub const ASSET_SOURCES: &[&str] = &[
    "RRSP",
    "Savings",
    "Gift",
    "Vehicle",
    "Stocks/Bonds/Mutual",
    "Household Goods",
    "Life Insurance",
    "Deposit on Purchase",
    "Other",
];
/// Liability types.
pub const LIABILITY_TYPES: &[&str] = &[
    "Credit Card",
    "Personal Loan",
    "Auto Loan",
    "Alimony",
    "Child Support",
    "Student Loan",
    "Wage Garnishment",
    "Income Tax",
    "Secured Line of Credit",
    "Unsecured Line of Credit",
    "Lease",
    "Auto Lease",
    "Other",
];
/// Down payment sources.
pub const DOWN_PAYMENT_SOURCES: &[&str] = &[
    "Personal Savings",
    "Home Sale Proceeds",
    "RRSPs",
    "Cash Gifts",
    "Non-Canadian Funds",
    "Other",
];
/// Other income types.
pub const OTHER_INCOME_TYPES: &[&str] = &[
    "Employment Income",
    "Retirement Income",
    "Support Payments",
    "Rental Income",
    "Investment Income",
    "Other",
];
/// Other income periods.
pub const OTHER_INCOME_PERIODS: &[&str] = &[
    "Weekly",
    "Biweekly",
    "Monthly",
    "Quarterly",
    "Semi Annually",
    "Annually",
    "Other",
];
/// Mortgage terms.
pub const MORTGAGE_TERMS: &[f64] = &[0.03, 0.06, 0.09, 1.0, 2.0, 3.0, 4.0, 5.0, 10.0];
/// Mortgage amortizations in years.
pub const MORTGAGE_AMORTIZATIONS: &[i32] = &[0, 1, 2, 3, 4, 5, 10, 15, 20, 25, 30, 35, 40];
/// Mortgage rate types.
pub const MORTGAGE_RATE_TYPES: &[&str] = &["Open", "Closed", "Convertible"];
/// Mortgage term types.
pub const MORTGAGE_TERM_TYPES: &[&str] = &["Fixed", "Variable"];
/// Payment frequencies.
pub const MORTGAGE_FREQUENCIES: &[&str] = &[
    "Monthly",
    "Semi Monthly",
    "Biweekly",
    "Accelerated Biweekly",
    "Weekly",
    "Accelerated Weekly",
];
/// Compounding periods.
pub const COMPOUNDED_PERIODS: &[&str] = &["Monthly", "Quarterly", "Semi Annually", "Annually"];
/// Document types.
pub const MORTGAGE_DOC_TYPES: &[&str] = &[
    "Purview",
    "Survey",
    "Credit/FICO Report(s)",
    "Mortgage Application",
    "Identification",
    "1st Mortgage Statement",
    "2nd Mortgage Statement",
    "Other Charges/Registrations",
    "Property Tax Bill",
    "Utility Bill(s)",
    "Notice of Assessment",
    "CRA Statement of Account",
    "Bank Statements",
    "Other Income Documents",
    "Other Property Documents",
    "Other Borrower Documents",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_normalization_folds_case_and_trims() {
        assert_eq!(normalize_email("  Ada@Example.com "), "ada@example.com");
    }

    #[test]
    fn email_key_is_stable_across_case() {
        assert_eq!(email_key("Ada@Example.com"), email_key("ada@example.com"));
        assert_eq!(email_key("ada@example.com").len(), 64);
        assert_ne!(email_key("ada@example.com"), email_key("bob@example.com"));
    }

    #[test]
    fn email_validation_is_conservative() {
        assert!(is_valid_email("ada@example.com"));
        for bad in [
            "",
            "ada",
            "ada@",
            "@example.com",
            "ada@example",
            "ada @example.com",
            "ada@example.com@x",
            "ada@.com",
            "ada@example.",
        ] {
            assert!(!is_valid_email(bad), "expected {bad} to be refused");
        }
    }

    #[test]
    fn range_bounds_are_inclusive() {
        let range = NumericRange {
            min: Some(1.0),
            max: Some(5.0),
        };
        assert!(range.contains(1.0));
        assert!(range.contains(5.0));
        assert!(range.contains(3.0));
        assert!(!range.contains(0.99));
        assert!(!range.contains(5.01));
    }

    #[test]
    fn an_open_bound_is_unconstrained_on_that_side() {
        let low = NumericRange {
            min: Some(10.0),
            max: None,
        };
        assert!(low.contains(10.0));
        assert!(low.contains(1_000.0));
        assert!(!low.contains(9.9));
        let high = NumericRange {
            min: None,
            max: Some(10.0),
        };
        assert!(high.contains(-1_000.0));
        assert!(!high.contains(10.1));
    }

    #[test]
    fn an_empty_range_is_unconstrained_and_matches_no_dimension() {
        let empty = NumericRange {
            min: None,
            max: None,
        };
        assert!(empty.is_empty());
        assert!(empty.contains(0.0));
    }

    #[test]
    fn a_malformed_range_is_refused() {
        let inverted = NumericRange {
            min: Some(5.0),
            max: Some(1.0),
        };
        assert!(!inverted.is_well_formed());
        assert!(!inverted.contains(3.0));
    }

    #[test]
    fn lifecycle_status_round_trips() {
        for status in [
            LifecycleStatus::Draft,
            LifecycleStatus::Posted,
            LifecycleStatus::Active,
            LifecycleStatus::Completed,
            LifecycleStatus::Declined,
            LifecycleStatus::Expired,
            LifecycleStatus::Cancelled,
        ] {
            assert_eq!(LifecycleStatus::from_str(status.as_str()), Some(status));
        }
        assert_eq!(LifecycleStatus::from_str("bogus"), None);
    }

    #[test]
    fn lifecycle_transitions_follow_the_matrix() {
        assert!(LifecycleStatus::Draft.can_transition_to(LifecycleStatus::Posted));
        assert!(!LifecycleStatus::Draft.can_transition_to(LifecycleStatus::Active));
        assert!(LifecycleStatus::Posted.can_transition_to(LifecycleStatus::Active));
        assert!(LifecycleStatus::Posted.can_transition_to(LifecycleStatus::Expired));
        assert!(LifecycleStatus::Active.can_transition_to(LifecycleStatus::Completed));
        for terminal in [
            LifecycleStatus::Completed,
            LifecycleStatus::Declined,
            LifecycleStatus::Expired,
            LifecycleStatus::Cancelled,
        ] {
            assert!(terminal.is_terminal());
            assert!(!terminal.can_transition_to(LifecycleStatus::Posted));
        }
    }

    #[test]
    fn offer_status_round_trips_and_terminality() {
        for status in [
            OfferStatus::Active,
            OfferStatus::Accepted,
            OfferStatus::Declined,
            OfferStatus::Expired,
            OfferStatus::Cancelled,
        ] {
            assert_eq!(OfferStatus::from_str(status.as_str()), Some(status));
        }
        assert!(!OfferStatus::Active.is_terminal());
        assert!(OfferStatus::Declined.is_terminal());
        assert!(OfferStatus::Accepted.is_terminal());
    }

    #[test]
    fn range_score_earns_partial_credit() {
        let range = NumericRange {
            min: Some(100.0),
            max: Some(200.0),
        };
        assert_eq!(range.score(None), 0.5);
        assert_eq!(range.score(Some(150.0)), 1.0);
        // below the minimum: value / min = 50 / 100 = 0.5
        assert_eq!(range.score(Some(50.0)), 0.5);
        // above the maximum: max / value = 200 / 300
        assert!((range.score(Some(300.0)) - 0.666_666_666_666_666_6).abs() < 1e-12);
    }

    #[test]
    fn message_status_round_trips() {
        for status in [
            MessageStatus::Moderating,
            MessageStatus::Accepted,
            MessageStatus::Rejected,
            MessageStatus::Seen,
            MessageStatus::Expired,
            MessageStatus::Archived,
        ] {
            assert_eq!(MessageStatus::from_str(status.as_str()), Some(status));
        }
        assert_eq!(MessageStatus::from_str("bogus"), None);
    }

    #[test]
    fn registration_status_round_trips() {
        for status in [
            RegistrationStatus::Submitted,
            RegistrationStatus::Updated,
            RegistrationStatus::Registered,
            RegistrationStatus::InProgress,
            RegistrationStatus::Suspended,
            RegistrationStatus::Deleted,
        ] {
            assert_eq!(
                RegistrationStatus::from_str(status.as_str()),
                Some(status)
            );
        }
        assert_eq!(RegistrationStatus::from_str("bogus"), None);
    }

    #[test]
    fn vocabularies_are_non_empty() {
        assert!(!CITIZENSHIP.is_empty());
        assert!(!PROPERTY_TYPES.is_empty());
        assert!(!MORTGAGE_TERMS.is_empty());
        assert!(!MORTGAGE_DOC_TYPES.is_empty());
    }
}

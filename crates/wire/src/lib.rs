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
}

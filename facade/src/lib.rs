// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # lend8 - Lend8 workspace namespace facade
//!
//! Every Lend8 crate is named `lend8::{leaf}` and is imported through this
//! facade; service-scoped contract crates nest under their service module.
//! The facade carries no platform knowledge the other way: `sentin8` never
//! references lend8.
//!
//! ## Quick start
//!
//! ```no_run
//! use lend8::wire::{email_key, normalize_email};
//! let key = email_key("Ada@Example.com");
//! let normalized = normalize_email("Ada@Example.com");
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Lend8:Accounts - person records, licences and roles.
pub mod accounts {
    pub use lend8_accounts_contracts as contracts;
}

/// Lend8:Mortgages - deals and the deal lifecycle.
pub mod mortgages {
    pub use lend8_mortgages_contracts as contracts;
}

/// Lend8:Offers - received and posted offers.
pub mod offers {
    pub use lend8_offers_contracts as contracts;
}

/// Lend8:Criteria - lender criteria boxes and the deal match.
pub mod criteria {
    pub use lend8_criteria_contracts as contracts;
}

/// Lend8:Amendments - deal amendment records.
pub mod amendments {
    pub use lend8_amendments_contracts as contracts;
}

/// Lend8:Sharing - one-shot share links.
pub mod sharing {
    pub use lend8_sharing_contracts as contracts;
}

/// Lend8:Messaging - deal chat and moderation.
pub mod messaging {
    pub use lend8_messaging_contracts as contracts;
}

/// Shared normalization rules: email keys, range bounds and status vocabulary.
pub mod wire {
    pub use lend8_wire::*;
}

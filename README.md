<!--
SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
SPDX-License-Identifier: Apache-2.0
-->

# Lend8:SDK - the Lend8 workspace facade

[![License: Apache 2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

## 1. Summary

The `lend8` crate is the namespace facade for the Lend8 vertical. Every Lend8
wire type is reachable as `lend8::{service}::contracts::…`, and the shared
normalization rules (email key, inclusive range evaluation, lifecycle status
vocabulary) are reachable as `lend8::wire::…`.

## 2. Motivation

The six Lend8 services must agree on how an email key is derived, how an
inclusive range is evaluated and which lifecycle status values exist. Keeping
those rules and the wire types in one workspace means the services cannot drift
apart, and a consumer depends on one tag-pinned repository rather than six.

## 3. Architecture & High-Level Design

```mermaid
graph TD
    Facade[lend8 facade] --> Wire[lend8-wire]
    Facade --> Accounts[lend8-accounts-contracts]
    Facade --> Mortgages[lend8-mortgages-contracts]
    Facade --> Offers[lend8-offers-contracts]
    Facade --> Criteria[lend8-criteria-contracts]
    Facade --> Amendments[lend8-amendments-contracts]
    Facade --> Sharing[lend8-sharing-contracts]
```

The workspace depends on the platform SDK by tag only
(`sentin8 = git = "https://github.com/Sentin8/sentin8-sdk", tag =
"sdk-v1.0.14"`); the platform SDK never references this workspace.

## 4. Key Traits and Data Structures

- `crates/wire` - `normalize_email`, `email_key`, `is_valid_email`,
  `NumericRange`, `LifecycleStatus`, `OfferStatus`.
- `crates/accounts/contracts` - `Person`, `Licence`.
- `crates/mortgages/contracts` - `Mortgage`, `MortgageBody`, `StatusBody`.
- `crates/offers/contracts` - `Offer`, `OfferBody`, `SettleBody`.
- `crates/criteria/contracts` - `Criterion`, `CriterionBody`, `MatchBody`,
  `MatchResult`.
- `crates/amendments/contracts` - `Amendment`, `AmendmentBody`.
- `crates/sharing/contracts` - `Share`, `ShareBody`.

## 5. Internal Implementation & Invariants

- The build rejects `unsafe`, and the workspace contains none.
- `lend8` facade re-exports each contract crate under its service module and
  the wire crate under `lend8::wire`.

## 6. Operations & Service Contracts

- `make build`, `make test`, `make lint` in this repository.
- The `tag` target prints the current SDK pin tag (`lend8-v{version}`).

## 7. Development

Build through the workspace Makefile (`make build`, `make test`).

## 8. Unresolved Questions / Future Designs

- Whether the services consume this facade by tag once it is released, or keep
  their own local validation helpers until then.

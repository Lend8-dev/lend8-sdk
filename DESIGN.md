<!--
SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
SPDX-License-Identifier: Apache-2.0
-->

# Lend8:SDK - Detailed Design Document

## 1. Scope & Context

The workspace owns the Lend8 wire contracts and the shared normalization rules.
It owns no platform infrastructure and no other vertical's code.

```mermaid
graph TD
    Facade[lend8 facade] --> Wire[lend8-wire]
    Facade --> Contracts[service contract crates]
    Contracts --> Platform[sentin8 facade]
```

## 2. Runtime Architecture

The workspace is a Cargo workspace with one facade crate and seven member crates
(`crates/wire` plus one contract crate per service). The facade re-exports each
contract crate under its service module and the wire crate under
`lend8::wire`.

## 3. Data Model

- `lend8::wire::NumericRange` - optional inclusive `min`/`max`, empty when both
  are absent, malformed when `min > max`.
- `lend8::wire::LifecycleStatus` - `draft`, `posted`, `active`, `completed`,
  `declined`, `expired`, `cancelled` with the transition matrix and terminal
  predicate.
- `lend8::wire::OfferStatus` - `active`, `accepted`, `declined`, `expired`,
  `cancelled` with the terminal predicate.
- `lend8::accounts::contracts::{Person, Licence}`.
- `lend8::mortgages::contracts::{Mortgage, MortgageBody, StatusBody}`.
- `lend8::offers::contracts::{Offer, OfferBody, SettleBody}`.
- `lend8::criteria::contracts::{Criterion, CriterionBody, MatchBody,
  MatchResult}`.
- `lend8::amendments::contracts::{Amendment, AmendmentBody}`.
- `lend8::sharing::contracts::{Share, ShareBody}`.

## 4. API Surface

The workspace exposes no HTTP API; it exposes library types and pure functions
that the services mirror in their own schemas and handlers.

## 5. Cross-Cutting Concerns

- Dependencies are tag-pinned; no path dependency links to the platform tree.
- The build rejects `unsafe`.

## 6. Failure Modes & Recovery

| Situation | Behavior |
|---|---|
| Malformed range (`min > max`) | `NumericRange::is_well_formed` is false and `contains` returns false |
| Unknown status string | `from_str` returns `None` |

## 7. Concurrency & Performance Model

The wire functions are pure and allocation-light; range evaluation is O(1).

## 8. Invariants, Insecure-Defaults Rejected, Unsafe Rationale

- An empty range is unconstrained but matches no dimension in a match score.
- A malformed range is refused, never silently widened.
- A terminal lifecycle status allows no transition.
- The build rejects `unsafe`.

## 9. Testing Strategy

Unit tests in `lend8-wire` and every contract crate pin the normalization,
range, status and round-trip behaviour.

## 10. Open Questions

- Whether the facade releases by tag in the same change as the services that
  consume it.

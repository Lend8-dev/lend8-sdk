<!--
SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
SPDX-FileCopyrightText: Copyright Contributors to the Lend8:SDK
SPDX-License-Identifier: Apache-2.0
-->

# Lend8:SDK - Business Requirements & Functionality

> Audience: product owners and business analysts. See [architecture](README.md)
> and [detailed design](DESIGN.md).

## 1. Business Purpose

The workspace is the shared contract plane for the Lend8 vertical: the wire
types and normalization rules every Lend8 service agrees on.

## 2. Business Scope

- The email key and conservative email validation shared by the accounts,
  sharing and criteria surfaces.
- The inclusive range evaluation shared by the criteria surface.
- The lifecycle status vocabulary and transition matrix shared by the
  mortgages, offers and amendments surfaces.
- The wire contract type for each service.

## 3. Business Rules & Invariants

- An email is keyed by its lowercase trimmed value.
- A range is inclusive on both bounds; an empty range is unconstrained.
- A terminal lifecycle status allows no transition.
- The wire types round-trip through JSON.

## 4. Target-User Roles & Use Cases

| Role | Use case |
|---|---|
| Service developer | Imports the wire types through the facade |
| Consumer | Depends on the facade by tag |

## 5. Dependencies & Reliance on Other Services

| Dependency | Purpose |
|---|---|
| Sentin8:SDK | Platform facade, pinned by tag |

## 6. Acceptance Criteria

- `make test` passes for every workspace member.
- The facade exposes every service contract module and the wire module.

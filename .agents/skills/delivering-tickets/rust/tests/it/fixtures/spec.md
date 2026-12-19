# PROJ-1: Demo — Spec

## 1. What the ticket does

Adds a discount rule.

## 2. AC table

| AC | Short text | Owner | Other service does | This project does | Screen / area | Mockup |
| --- | --- | --- | --- | --- | --- | --- |
| AC01 | Discount 10% over 100 | local | — | compute | cart | — |
| AC02 | Show server total | display | returns total | show | cart | — |
| AC03 | Old rule kept | not a bug (PO) | — | — | — | — |

## 3. API

| API | New / changed | Request / response change | AC |
| --- | --- | --- | --- |

## 4. Screens / modules

Cart.

## 5. Questions and decisions

| # | AC | What is unclear | Options | Recommendation (bound to the AC) | Decision | Source (doc / user, date / default: rule) | Long-lived? |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Q1 | AC01 | rounding | up / down | down | | | no |

## 6. Plan (lite mode only)

| AC | Files (new / changed) | Change | Unit / component tests | E2E | Visual | Real API |
| --- | --- | --- | --- | --- | --- | --- |
| AC01 | `src/discount.js` | add rule | `src/discount.test.js`: 10% over 100 | — | — | — |
| AC02 | `src/cart.js` | show total | `src/cart.test.js`: total shown | — | — | — |

## 7. Source change history

| Date | Source (old → new version) | AC | Kind (added / changed / removed / wording) | Change (quote) | Impact (slice, file, test) | Found in phase |
| --- | --- | --- | --- | --- | --- | --- |

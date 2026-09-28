# Phase 3a-II — measured blast radius and the D9 recommendation

**As of** `174598ec8` (branch `engine/onstack-phase-3a-ii`, 2026-09-21), after
Phase 3a merged as `be463a814`. Every number below is labelled **measured**
(compiler) or **static** (classifier); nothing is inferred silently.

## 1. Why this document exists

The charter (§9) sizes 3a-II as "~495 `StackEntry` literal rewrites across ~137
files via E0451". That figure is a static census. Phase 3a's own probe found a
static census overcounted by 7× (142 claimed → 20 real), so the charter's
number was re-derived from scratch before planning against it.

It re-derives to **498**, agreeing with the charter. The charter was right.

## 2. Two compiler behaviours that invalidate the obvious probe

Both were established with minimal standalone `rustc` repros, not inferred.

### 2.1 Type-check errors MASK privacy errors

`E0451` (private field in a struct literal) is emitted by rustc's **privacy
pass**, which never runs if **type checking** already failed. `E0616` (private
field *read*) is a type-check error.

| repro | contents | result |
|---|---|---|
| A | one literal **and** one read | `E0616` only |
| B | identical literal, read removed | `E0451` appears |

So privatizing the field and counting `E0451` reports **zero** — not because
there are no literal sites, but because 47 reads abort the compile first. A
naive probe reads this as "no work to do".

### 2.2 A failed lib target means test targets are never built

`error: could not compile 'phase-engine' (lib) due to 60 previous errors` —
after which cargo builds neither the lib-*test* target nor `tests/`. Since
**465 of 498** breaking sites are in test code, any mutation probe that breaks
the lib measures only the production subset. This is the same trap recorded in
Phase 3a: `cargo check --all-targets` succeeds without building the integration
binary.

**Consequence:** the full count is **not reachable by probing at all** —
reaching test targets requires the lib to compile, which the mutation prevents
by construction. The total is necessarily static; only the production subset is
measurable.

## 3. Calibration — what each usage form does under each mutation

Each form compiled in **isolation** (per §2.1, errors mask each other).

| usage form | privatize | rename |
|---|---|---|
| full literal naming the field | `E0451` | `E0560` |
| functional update `..base` | `E0451` | **compiles clean** |
| pattern `{ a, .. }` | clean | clean |
| pattern naming the field | `E0451` | `E0026`/`E0027` |
| field read | `E0616` | `E0609` |

**Load-bearing:** functional-update literals break under privatization but are
**invisible to a rename probe**. A rename-based count is a lower bound, not an
answer. Patterns using `..` are genuinely free under both.

## 4. Measurements

### 4.1 Read surface — MEASURED, complete

| where | reads | files |
|---|---|---|
| engine lib (`E0609`, rename probe) | 48 | 17 |
| engine tests + downstream (`E0616`, `pub(crate)` probe) | 43 | 24 |
| **total** | **91** | |

Downstream split: 24 engine integration tests, 18 `phase-ai`, 1
`manabrew-compat`. Concentrations: `game/stack.rs` 20 (all inside
`#[cfg(test)]`), `spell_controller_is_derived.rs` 7,
`phase-ai/src/policies/self_protection_classify.rs` 5.

A naive `grep '\.controller'` returns 4,540 in engine lib alone — it counts
`GameObject.controller`, `TypedFilter.controller` and every same-named field.
The compiler's 91 is the real surface.

### 4.2 Literal surface — STATIC total, MEASURED production subset

Classifier: brace-matched extents, comments stripped, `PoppedStackEntry`
excluded, `#[cfg(test)] mod` spans brace-matched.

| category | sites | breaks? |
|---|---|---|
| construction naming `controller` | 456 | yes |
| construction, functional update `..base` | 5 | yes — rename-invisible |
| pattern naming `controller` | 36 | yes |
| pattern, rest-only `{ .. }` | 2 | no |
| **total breaking** | **498** | vs charter ~495 |

Split: **465 test code / 33 production**.

**Cross-validation:** the compiler independently flagged 12 production sites
across 9 files; **all 9 appear in the classifier's production set** (zero
misses). The 33-vs-12 residual is accounted for by targets cargo never reached
(`engine-wasm` 3, `manabrew-compat` 3, `engine/src/bin/` 1) plus the
rename-invisible FRU forms of §3. Not drilled further: low marginal value
against a 498 total.

### 4.3 Concentration

`game/stack.rs` alone holds 56 sites; the top five files hold ~124 (25%). The
sweep is concentrated, not evenly smeared across 137 files.

## 5. D9 — the charter's open decision

The charter leaves a fork: **`class()` as the only public controller reader**
versus **a plain accessor with that claim dropped**.

**Measured input:** `StackEntryKind::class()` has exactly **one** consumer
(`game_state.rs:17331`, inside `matches_stack_ability_kind`), and
`StackObjectClass` has **zero** consumers outside `game_state.rs`. The charter
assumed three.

**Recommendation: the plain accessor.** Drop the enforcement claim.

1. The live-controller authority is already `stack::stack_object_controller`
   (4 non-test callers: `stack.rs:1482`, `elimination.rs:974`,
   `casting.rs:799`, `ability_utils.rs:790`). The field is not that value.
2. `derived_views.rs:109` documents the field as the CR 112.2 **by-default**
   controller — "rules state, replay-load-bearing" — a distinct, legitimate
   value with legitimate readers.
3. Routing 91 reads through a 3-variant classification enum adds ceremony
   without preventing the error enforcement was meant to prevent (reading the
   by-default value when the live one was wanted). That error is prevented by
   *naming*, not by enum shape — and folding the controller into `class()`
   would make its single consumer serve 91 unrelated callers.

## 6. Consequences for the plan

- **Migration order is forced:** accessor + 91 read rewrites first; the literal
  sweep cannot be measured until reads compile (§2.1).
- **A constructor is net-new API.** `impl StackEntry` currently has only
  `ability()` / `ability_mut()` — there is no existing constructor to change.
- **`Option<PlayerId>` needs `#[serde(default, skip_serializing_if)]`.**
  `StackEntry` is a bare 4-field struct (`id`, `source_id`, `controller`,
  `kind`) with no serde attributes on `controller`.
- **The 5 FRU sites need rewriting, not adapting** — `..base` is illegal across
  a privacy boundary regardless of constructor shape.
- **Bump #1 is wider than "five surfaces"**, and includes two hardcoded
  numerals:
  - `lobby-broker/src/protocol.rs:570` `PROTOCOL_VERSION = 76`
  - `lobby-broker/src/protocol.rs:1697` `assert_eq!(MIN_SUPPORTED_PROTOCOL, 75)`
  - `server-core/src/protocol.rs:3263`
    `fn protocol_version_is_76_for_cost_reduction_order_election()` — the
    numeral is **in the function name**
  - `client/src/adapter/ws-adapter.ts:532` `PROTOCOL_VERSION = 76`
  - `scripts/check-protocol-version.mjs:15` `= UPSTREAM_MAIN(71) + 5` → `+ 6`
    (the checker **pins** the value; it does not merely enforce agreement)
- **`StackEntry.tsx:188`** is `details?.controller ?? entry.controller`. When
  `entry.controller` becomes optional the chain needs a third rung —
  `PlayerId::default()` is seat 0, a real player.
- **`spell_controller_is_derived.rs`** (2,486 lines, 50 tests) is the largest
  affected test file and already proves the sweep is keyed on the *derived*
  controller, not the field — which is what makes 3a-II's CR 800.4a test
  tractable.

## 7. Reproducing

```bash
# read surface (engine lib), unmasked by renaming instead of privatizing
#   controller -> controller_zz in the StackEntry block only, then:
cargo check -p phase-engine --all-targets --message-format=short   # E0609 reads, E0560 literals

# external surface: pub(crate) instead, so the lib compiles and downstream is reached
cargo check <all members except feed-scraper, phase-server> --all-targets
```

Both mutations must assert `git diff --numstat` is exactly `1/1` before
measuring, or a failed splice silently yields a clean baseline reported as
"no work to do".

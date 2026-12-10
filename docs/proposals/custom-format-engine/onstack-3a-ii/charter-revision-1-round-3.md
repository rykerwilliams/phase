# Charter revision 1, round 3 — `onstack-3a-ii`

**Read this with `phase-charter-round-13` and `phase-charter-errata`. The charter
is frozen; this document governs where it disagrees with the charter, exactly as
the errata does.** It is a **revision**, not an erratum, by the errata's own
opening definition (`phase-charter-errata:7-10`): it changes two remaining
phases' **scope** and amends one phase's **deferral list**. Both substantive
decisions — *route the unrouted reads and writes in phase 1*, and *extend to the
real root set rather than deferring or declaring the class* — were taken by the
user and are not reopened here. This document authors the revision text and works
out its consequences.

**This file supersedes `phase-charter-revision-1-round-2` in its entirety, which
in turn superseded `phase-charter-revision-1`.** It is a new file rather than an
edit, because nothing under `.git/engine-implementer-runs/` is tracked by git and
an in-place edit there is irreversible — that mistake already destroyed one
artifact in this run. Rounds 1 and 2 are left intact as the record of their
rounds. Where this document is silent, round 2's text is carried forward verbatim
rather than dropped — every section below either restates round 2's content or
supersedes it, so **this document stands alone as the governing text.**

```
Authored at          2026-11-08
Round                3 of a loop bounded at 4 (two cycles remain after this one)
Governs              phase 1 (index 1 of 4) and phase 2 (index 2 of 4)
Candidate read       889a1ffcd003decdc4883a8d2759dbda2aa76b18 (round 18)
                     worktree /home/rajah/git/phase/.claude/worktrees/onstack-3a
PHASE_BASE_SHA       85a8d7ee50920b77457cfe4373e02fc1e51d0d03
Warrant              phase-fit Entries 145-148; charter review round 1 (2 HIGH /
                     5 MED / 4 LOW) and round 2 (2 BLOCKERS / 2 MED / 5 LOW)
Blocking trend       cycle 1: 2 blocking. cycle 2: 2 blocking. This cycle closes
                     BOTH completely rather than partially, which is why the
                     flat series is treated as a convergence failure and not as
                     a steady state.
```

### Round 2 → round 3 section map, so a reader of round 2 can follow

| round 2 | round 3 | change |
|---|---|---|
| §1 | **§1** | same holding; **M1** repaired — the construction-vs-pattern discriminator no longer claims the census as its source; the negative limb's cross-reference to §3.1 class 3 is re-keyed to the rule-plus-register form |
| §2 | **§2** | same holding and same replacement text; **BLOCKER 2(b)** repaired — the mechanism-coverage sentence at round 2's `:390-393` is replaced with the true claim (classification travels, routing does not); **L3** repaired — the replacement block is labelled `:2274-2278`, which is what it reproduces; **L4** repaired — the derive-mediated read is demoted to context and is no longer offered as a warrant for admitting the root |
| §3.1 | **§3.1** | **BLOCKER 1(a)** and **BLOCKER 2(a)**: class 3's totality is replaced by a **rule plus a register** naming all three members and declaring the register's three reach limbs; a **sixth class** is added for a red in a root no phase's scope admits |
| — | **§3.1a** | **new. BLOCKER 1(b)**: the landing phase, the admissible repair and the phase-fit arithmetic for **each** of the three declared instruments, with the reviewer's phase-1 proposal evaluated rather than adopted — conclusion sustained, its cited warrant corrected, and two measured obstacles the proposal did not name |
| §3.2 | **§3.2** | unchanged in substance; **L2** repaired — the per-target obligation is re-cited to `:1100-1102` |
| §3.3 | **§3.3** | **M2**: a third mandated census edit (**Edit C**) for the undeclared reach in census `:171-187`; Edits A and B unchanged |
| §3.4 | **§3.4** | unchanged |
| §4 | **§4** | unchanged in substance; the gap-2/gap-3 further-reach paragraph now points at Edit C as well as Edit A |
| §5 | **§5** | the added deferral entry is re-written for BLOCKER 1 (register, not totality) and BLOCKER 2 (classification vs routing); **L3** repaired — the protocol citation becomes `:3069-3113` with step 5 at `:3092-3113` |
| §6 | **§6** | re-derived for the cycle-3 scope, not inherited; every cycle-2 cell re-stated with whether it moved |
| §7 | **§7** | the `planner/mod.rs:3168` bullet grows to all three declared instruments and is re-written for §3.1a; **L3** repaired — phase 2's goal closes at `:2268` |
| §8 | **§8** | extended with round 3's measurements; **L1** repaired — the `serde_json::to_value` coordinate is `:491`, not `:490` |
| §9 | **§9** | extended with the two measurements round 3 declines to make and why |

**No cardinality is asserted anywhere in this document for the governed
population, and none may be inferred from it.** Every coordinate named below is an
**existence finding at a named line**, verified by reading that line. No list in
this document is a population, and no list's length is a figure. The reasons are
accumulated, not rhetorical:

- Entry 145's floor of 12-in-8-files is a floor from a strict unambiguous-receiver
  regex that misses the indirect `let entry = <stack expr>;` form.
- Review 19's 57 over-admits receivers against 1687 `.controller` code-line
  occurrences in one directory, dominated by `GameObject.controller`.
- The orchestrator's `\.entry\.controller` instrument **both** over-admits (it
  matches the *accessor call* `.entry.controller_for_unwidened_representation()`)
  **and** under-reaches (it misses the indirect form that §4's second write is).
- This document's own root sweep is a **token** sweep for `StackEntry`, which
  misses any site where the type name never appears in the file.

That is the seventh revision of a `.controller` figure in this run. **The only
instrument with no reach gap is the compiler**, at claim 1's pass-2 rename run
`--all-targets`, which per `:1090-1091` already reaches every root this revision
touches. Every scope statement below is a **rule over receivers and syntactic
positions**, never a list.

**One exception, stated so it is not mistaken for a relapse.** §3.1's class 3 now
names a **register** with three members, and §3.1a reasons over those three. A
register is not a population: `BUCKET_A_DECLARED` is a tracked `const` whose
membership is set by adjudication and checked for regenerability line by line
(census `:625-629`), and counting its members is reading a declaration, not
measuring a tree. The register declares its own reach in §3.1 and the declaration
is part of the rule.

---

## 1. Phase 1's Scope-rule entry — revised

### Superseded text — **two** charter coordinates, each quoted in full

**(a) `phase-charter-round-13:1072-1073`:**

```
- `crates/engine/src/source_census.rs`, `crates/engine/tests/integration/`
  (new census module + its `mod` line in `tests/integration/main.rs`).
```

**(b) `phase-charter-round-13:1068-1071`** — the out-of-engine reader bullet,
whose last sentence (`:1070-1071`) is a **factual error** in the charter and not
only a scope limit. Round 1 missed it. The whole bullet, quoted so the replacement
is unambiguous about what survives:

```
- `crates/phase-ai/src/`, `crates/manabrew-compat/src/`, `crates/phase-llm/src/`
  — out-of-engine reader call sites, including the policy and search predicates
  that are exclusion-shaped (term 1b). `crates/engine-wasm/src/` and
  `crates/server-core/src/` hold **constructions only**; those are phase 2's.
```

**Measured, and the reason (b) must change: it is false for `engine-wasm`.**
`crates/engine-wasm/src/lib.rs:4323` is `entry.controller = PlayerId(0);`, where
`entry` is bound from `state.stack.front_mut().expect("legacy Ready has a stack
entry")` and is therefore `&mut StackEntry` — a raw **assignment**, not a
construction, inside `#[cfg(test)] mod restored_card_db_requirements_tests`. That
file does also hold constructions (a field-init **shorthand** at `:4069` inside a
`StackEntry` literal opened at `:4066`; colon-form fields at `:6888` and `:8835`),
so the sentence is wrong by **omission of the write**, not wrong wholesale.

**And it is true for `server-core`, verified rather than assumed.** Every
`.controller` receiver in `crates/server-core/src/filter.rs` is a
`TriggerOrderGroup` or a `PendingTrigger` — `:709`, `:731`, `:795`, `:807`,
`:829`, `:843`, `:897` read `TriggerOrderGroup.controller`; `:737`, `:937`, `:950`
read `PendingTrigger.controller`; `:774` and `:779` are `TriggerOrderGroup`
literals; `:612` is a function parameter. `crates/server-core/src/session.rs:4557`
is a `TypedFilter::controller()` builder call. The crate's only governed site is
the `StackEntry` **construction** at `session.rs:9256-9259`. **So (b) is repaired
by narrowing the claim to `server-core`, not by deleting it.**

### Replacement text (phase 1) — authoritative from here

Replacing `:1068-1071` in full — only the final sentence changes; the first two
lines and the `term 1b` clause are carried forward verbatim:

```
- `crates/phase-ai/src/`, `crates/manabrew-compat/src/`, `crates/phase-llm/src/`
  — out-of-engine reader call sites, including the policy and search predicates
  that are exclusion-shaped (term 1b). `crates/server-core/src/` holds
  **constructions only**; those are phase 2's. `crates/engine-wasm/src/lib.rs`
  holds constructions (phase 2's) **and one raw assignment** (phase 1's, limb
  (ii) — see the role-admitted entry below).
```

Replacing `:1072-1073` in full:

```
- `crates/engine/src/source_census.rs`.
- `crates/engine/tests/integration/`, `crates/phase-ai/tests/`,
  `crates/state-codec/tests/`, and `crates/engine-wasm/src/lib.rs` — **admitted by
  ROLE and not by file list.** Four admissible edit shapes, and nothing else:
  - **(i)** a **read** of `StackEntry.controller`, routed through the live reader
    set §1's measurement names — `StackEntry::by_default_controller()` for the
    snapshotted by-default fact; `game::stack::stack_object_controller(..)` for
    "who controls this right now"; `controller_for_unwidened_representation()`
    for a destination that does not yet represent absence; and, where the site's
    question is resolution-time, `resolving_object_controller(..)`, subject to
    the visibility note below. **The authority is chosen by the SITE'S QUESTION,
    not by a closed pair.** A **destructuring pattern that binds the controller**
    is a read and is limb (i)'s, matching phase 2's claim 1 (`:2291-2296`).
  - **(ii)** a **raw assignment** to `StackEntry.controller`, routed through the
    single write authority `StackEntry::replace_controller()`.
  - **(iii)** the `Option`-shaped consequence, at a call site in one of these
    roots, of limb (i), limb (ii), or phase 1's claim 2's widening of the
    live-controller authorities.
  - **(iv)** the new census module and its `mod` line in
    `tests/integration/main.rs` — the superseded entry's whole content, carried
    forward unchanged — plus the census's own residual **attribution** text and
    its **reach declarations** (§3.3 below), and the register bookkeeping §3.1a
    forces.
  **Out of bounds inside these roots:** every **construction** of the governed
  field, which stays **phase 2's** per phase 1's deferral list; and the census's
  own planted fixtures, needles and prose quotations of read, write or
  construction patterns, which are string literals and prose, not accesses, and
  must not be "routed". **A construction is distinguished from limb (i) by
  SYNTACTIC POSITION, not by punctuation** — see the discriminator below.
  **A site that is a DECLARED INSTRUMENT under §3.1's class 3 is governed by
  §3.1a**, which names each one's landing phase and repair; where §3.1a's
  contingency leaves one declared, routing it is out of bounds.
```

### The negative limb's discriminator — replaced, because round 1's failed

Round 1 excluded constructions "in **both** spellings — the colon form
`controller: p` and the field-init **shorthand** form, a bare `controller` with no
colon", and glossed it as *"A shorthand construction has no dot and no colon."*
**That gloss does not discriminate**, and it misclassifies limb (i)'s own work: a
**destructuring pattern that binds the controller** also has no dot and no colon,
and round 1's limb (i) assigns that to phase 1. Both spell a bare `controller,`.
Measured live instances of the ambiguity:

| coordinate | what a bare `controller,` is there |
|---|---|
| `crates/engine/tests/integration/stack_entry_node_reach.rs:510` | a genuine `StackEntry` field-init **shorthand** (literal opened `:507`) — **phase 2's** |
| `crates/engine-wasm/src/lib.rs:4069` | likewise, a `StackEntry` field-init shorthand (literal opened `:4066`) — **phase 2's** |
| `crates/engine/tests/integration/loop_period_accessor_answers.rs:39` | a field-init shorthand on an unrelated `Answers` literal — **outside the class entirely** |
| `crates/phase-ai/tests/projection_turn_control_submitter.rs:84`, `:192`, `:203` | a local binding / function parameter named `controller` — **outside the class entirely** |

**The discriminator, stated two ways so an executor has both a syntactic rule and
a compiler one:**

1. **Syntactic position.** A **construction** is a field-name occupancy in an
   **expression** position — inside a struct-literal expression `StackEntry { … }`
   — whether or not it carries a colon. A **pattern** is a field-name occupancy in
   a **pattern** position: after `let`, in a `match` arm, in an `if let`/`while
   let`, or in a function parameter's pattern. A pattern that binds the controller
   is a **read** (limb (i)); an expression-position occupancy is a
   **construction** (phase 2's). Neither is decided by punctuation.
2. **The error codes the charter already supplies**, for the executor who prefers
   the compiler over the eye. At claim 1's pass-2 **rename**: a struct literal
   naming the field reds **`E0560`** (`:1094-1095`); a pattern naming it reds
   **`E0026`/`E0027`** (`:2296`). These are different codes on the same rename, so
   the pass-2 error list separates the two classes mechanically, with no judgement.

**The discriminator above is this revision's own, and the round-2 attribution to
the census is withdrawn** *(M1, cycle 2)*. Round 2 presented it as *"the census's
own, lifted into the scope rule"*. That is a citation to an adjacent proposition
— the same defect cycle 1 found in load-bearing text — and it is measurably not
what the census says:

- The census's subject in that bullet is why constructions are invisible to every
  **key**, and its stated cause is **needle shape, not reach**: *"Cause: NEEDLE
  SHAPE, not reach — the keys do walk these files"* (census `:322-323`),
  *"NEITHER a paren NOR a dot is universal across the three keys"* (`:323-325`).
- Its word *"POSITION"* at `:321-322` is contrasted with **line presence** —
  *"meaning the field-init POSITION, which is not the same claim as 'no key member
  sits on a construction LINE'"* — not with pattern position.
- Its invariant is *"a field-init position holds neither a call spelling nor a
  dot"* (`:339-341`). **A destructuring pattern that binds the controller holds
  neither either**, so that invariant classifies a pattern **identically** to a
  construction. It cannot be the source of a rule whose whole job is to separate
  them.
- **Measured:** the token `destructur` occurs **0** times in the census module.
  The census does not mention destructuring patterns anywhere.

So: the census is the right citation for *"position, not punctuation"* **against
needle shape**, and it is cited for exactly that below and nowhere else. The
construction-vs-pattern rule rests on the two limbs above — the syntactic-position
rule and the charter's own error codes — each of which is self-sufficient. The
census's `:320-325` sentence is quoted in §8 as a **concurring** statement that
punctuation is the wrong key, which is true and is all it says.

### The reader set, named rather than abbreviated — and one visibility contingency

Round 1's limb (i) named a **closed pair**
(`by_default_controller()` / `controller_for_unwidened_representation()`). That is
**materially wrong**, and would have given an executor a textual reason to refuse
the semantically correct routing. Measured:

| authority | coordinate | visibility | its question |
|---|---|---|---|
| `StackEntry::by_default_controller` | `crates/engine/src/types/game_state.rs:21853` | `pub` | the **snapshotted** by-default fact; its own rustdoc at `:21846-21848` says *"Rules state, **snapshotted**: deliberately NOT revised by a later CR 613.1b control-changing effect. For 'who controls this right now', use `game::stack::stack_object_controller`."* |
| `game::stack::stack_object_controller` | `crates/engine/src/game/stack.rs:1459` | `pub` | **who controls this right now** |
| `StackEntry::controller_for_unwidened_representation` | `game_state.rs:21893` | `pub` | a representation destination that does not yet represent absence |
| `StackEntry::replace_controller` | `game_state.rs:21929` | `pub` | the single **write** authority (limb (ii)) |
| `game::stack::resolving_object_controller` | `game/stack.rs:1501` | **`pub(crate)`** | the resolving object's pinned snapshot |
| `game::derived_views::announcement_window_controller` | `crates/engine/src/game/derived_views.rs:2852` | **private** (module-local `fn`) | the narrower announcement-window authority |

**Why the closed pair was a defect and not a shorthand.** The **22** landed
`Some(..)` lines this revision ratifies (§1's measured ratification below) are
`stack_object_controller(..) == Some(x)` — the authority round 1's limb (i) did
not name. An executor reading round 1 literally had grounds to rewrite them to
`by_default_controller()`, which answers a **different question** by that
function's own rustdoc, and to call the landed work non-compliant.

**The reader set is a FLOOR, not a closed set, and the charter says so.** Claim 2
(`:1111-1121`) states the set is **four-way** and that **"the cardinality is the
plan's to measure, and the four names above are a floor, not a closed set."** This
revision therefore names the set and does **not** close it. §3.1a adds one member
to it; that addition is governed there, and it is why the floor reading matters in
practice rather than only in principle.

**One internal charter inconsistency, recorded so a later reader does not
"reconcile" it the wrong way.** §6 at `:3046-3049` calls the lockstep set
**three-way** (omitting `resolving_object_controller`); claim 2 at `:1111-1115`
calls it **four-way** and `:755` carries the correction *"the live-controller
authority set is four-way, not three-way"*. **Claim 2 and `:755` govern**; §6's
`:3046` is the pre-correction phrasing left in place. This moves **no** phase-fit
figure: three-way and four-way are both lockstep-one-unit arguments, and §6's
conclusion (`:3056`, "**One unit.**") is reached under either.

**The visibility contingency, admitted rather than closed.** Two of the six
authorities are not reachable from a separate-crate target:
`resolving_object_controller` is `pub(crate)` and `announcement_window_controller`
is private. **This revision does not claim that no site in the newly admitted
roots needs one of them** — that claim would require the compiler, which this
document cannot run, and claim 2 has already declared the authority set a floor.
So: **if a site's question is resolution-time or announcement-window, the phase
plan widens that authority's visibility, and the widening is authorized here.**
ΔT2 for the widening is **0**: `crates/engine/src/game/stack.rs` is already an
explicit phase-1 scope path (`:1052-1054`) and `derived_views.rs` is already
changed inside `crates/engine/src/game/` (`:1055-1062`, which names its
announcement-window authority by hand at `:1059-1061`). Neither adds a path.

### Why a role limit, and not "only the files holding a raw access"

**A file-set scope is not expressible here, and a scope an executor cannot
evaluate in advance is not an executable scope.** Defining the admitted files as
"those holding a raw `StackEntry.controller` access" requires an instrument that
can enumerate that set in advance. Entry 145 is the proof that none exists: three
instruments were tried on one subset and returned three different answers, because
separating the governed receivers from the 1687 `.controller` occurrences in that
directory needs the receiver's **type**, which no text rule can see. The only
instrument with full reach is claim 1's pass-2 rename — whose error list exists
only *after* the executor has edited the tree, so it cannot be the thing that tells
the executor in advance which files it may touch, and cannot be materialized into
`SCOPE_PATHS` at scope-freeze.

**The role limiter, not a file list, is what makes the scope narrow.** This is the
form every other entry in phase 1's frozen Scope rule already takes:
`crates/engine/src/game/` is admitted wholesale and limited by the role "reader
call sites" (`:1055`); `crates/phase-ai/src/` likewise (`:1068-1069`). The revision
gives these roots the same treatment the four `src` roots already have — a
directory plus the role — rather than inventing a second, file-keyed form of scope
statement. The executor's actual advance question is *"may I touch this file?"*,
and the answer is **yes, for these four shapes**; whether a given hunk is in scope
is then decidable per hunk, locally, with no count and no enumeration.

**What a role limiter does NOT do, stated here because §2 and §3.1's class 6 both
turn on it.** The role limits what an executor may do *inside an admitted path*.
It does not admit a path. The set of admitted paths is still a literal list — four
entries above — because charter mode requires it: *"scope entries are literal
paths or directories, no globs — the orchestrator's frozen `SCOPE_PATHS`
representation and T2 directory expansion consume concrete paths."* A root outside
that list is outside phase 1's scope however well the role describes what is in it.
That asymmetry is the whole content of class 6.

**The negative limb carries the narrowness.** Constructions stay phase 2's, and
the discriminator above is syntactic-position-plus-error-code rather than
punctuation, so a reader who keys on `controller:` cannot install a fresh blind
spot in the act of closing the old one.

**Measured, and the single strongest argument for this form: the superseded
parenthetical was already false at the candidate.** The review span
`85a8d7ee5..889a1ffcd` changes **four** paths under `crates/engine/tests/`, not
two:

| path | numstat | nature |
|---|---|---|
| `stack_entry_controller_classification_census.rs` | `4806/0` | the census module — the parenthetical's own content |
| `main.rs` | `1/0` | its `mod` line — likewise |
| `spell_controller_is_derived.rs` | `21/21` | **not** the parenthetical's content |
| `context_ref_slot_hygiene.rs` | `1/1` | **not** the parenthetical's content |

Every one of the **22** added non-header lines in those two files contains
`Some(`; the control — added non-header lines *without* `Some(` — is **0**. They
are `stack_object_controller(..) == X` → `== Some(X)`: limb (iii), compiler-forced
by claim 2's widening. So phase 1's executor was already, and correctly, editing
files in that directory under the role the four `src` roots carry, because the
widening left it no choice. **The revision ratifies a reading the landed candidate
already embodies; it does not invent one.** No accepted-chain commit is reverted
or re-done.

**No new API on the four `pub` members, measured — and the two non-`pub` members
are the contingency above, not an omission.** `by_default_controller`,
`controller_for_unwidened_representation`, `replace_controller` and
`stack_object_controller` are each already `pub`, and
`ResolvedStackPushCommand.entry` is `pub entry: Box<StackEntry>`
(`crates/engine/src/types/resolved_commands.rs:1377`). A separate-crate target can
therefore route a read through either of the first two or through
`stack_object_controller`, and the raw write through `replace_controller`, with no
visibility change at all. **§3.1a adds one `pub` member to `impl StackEntry`**;
that is the only net-new API this revision authorizes, and its unit and path
arithmetic is derived there and re-checked in §6.

---

## 2. Phase 2's Scope-rule entry — revised

### The defect round 1 did not reach: it answered the directory, not the class

Round 1 corrected phase 1's scope for **one** directory. The class is wider, and
**no phase's scope admits the rest of it.** Measured against the frozen charter:

```
lines containing "state-codec"     in phase-charter-round-13  ->  0
lines containing "phase-ai/tests"  in phase-charter-round-13  ->  0
  controls: "engine-wasm" -> 4,  "server-core" -> 5,  "phase-server" -> 5
```

Phase 1's scope lists `crates/phase-ai/src/` (`:1068`); phase 2's lists
`crates/phase-ai/src/` for constructions (`:2279`). **Neither names
`crates/phase-ai/tests/`, and neither names `crates/state-codec` at all.** Yet
both roots hold governed sites, verified by reading each line:

**Reads** — raw `StackEntry.controller` in a separate-crate integration-test
target, `.map(|entry| entry.controller)` over `runner.state().stack.iter()`:
`crates/phase-ai/tests/ai_quality.rs:2957`, `:3098`, `:3329`, `:3429`.

**Constructions** — the field named inside a `StackEntry` literal:
`crates/phase-ai/tests/retarget_fallback_action.rs:94` (literal opened `:91`),
`:251` (`:248`), `:400` (`:397`); `crates/phase-ai/tests/scenarios.rs:1130`
(`:1127`); `crates/phase-ai/tests/ai_quality.rs:1706` (`:1703`);
`crates/state-codec/tests/integration/full.rs:466` (`:463`).

**The construction at `full.rs:466` is what warrants admitting
`crates/state-codec/tests/`, and it suffices** *(L4, cycle 2)*. Round 2 offered a
third sub-item — a derive-mediated read at `full.rs:491`, `serde_json::to_value(&state)`
over a `GameState` whose `departed_stack_spells` holds the `:463` entry — as
though it were a second warrant. **It is not a warrant and is demoted to context
here.** Per charter `:1235-1237` the derive's read of the field is *"in generated
code, inside the defining module, naming no accessor"*; `full.rs:491` is that
generated code's **invocation**, not a site any phase edits. Admitting a root
because a call there invokes a derive would admit every root that serializes a
`GameState`. The construction at `:466` is an edit site in that root, it is
phase 2's work class, and it carries the admission on its own. The derive-mediated
read is retained below only as the **live instance** that forces §3.1's class 4 —
which is a statement about the *green-tree proof's* reach, not about scope.

### Replacement text (phase 2) — authoritative from here

Replacing **`:2274-2278`** by extension (round 2 labelled this block `:2274`; it
reproduces `:2274-2278`, which is what it replaces — **L3**), and `:2279-2280` by
extension:

```
- `crates/engine/src/`, `crates/engine/tests/integration/`,
  `crates/phase-ai/tests/`, `crates/state-codec/tests/` — construction sites.
  This includes the type's **declaring file** and the inline `#[cfg(test)]`
  module(s) inside it, which is where the in-module half of this phase's goal
  lives; that file is already a path on this phase's list and the inline modules
  add none.
- `crates/phase-ai/src/`, `crates/engine-wasm/src/`, `crates/server-core/src/`,
  `crates/manabrew-compat/src/`, `crates/phase-server/src/` — construction sites.
```

The `crates/phase-llm` measurement clause at `:2281-2285` is **not** touched and
stands verbatim.

**Why this is permitted.** `/engine-implementer` permits re-scoping a **remaining**
phase, and phase 2 is remaining — no candidate has landed in it and no plan has
been dispatched for it. Phase 1 is likewise not accepted (Entry 145: "no Step 7
acceptance is recorded").

**Why phase 2 and not phase 1 takes these.** They are constructions, and phase 1's
deferral list already assigns *every* construction-site rewrite to phase 2
(`:2217-2219`). This grows phase 2's **paths**, not its **work class**: phase 2 was
already chartered over exactly this shape of site in five other roots.

### The root sweep that found them, with its reach gap declared — and what the declaration does and does not buy

A token sweep for `StackEntry` over `crates/**/*.rs`, excluding `crates/engine/src/`
and `crates/engine/tests/`, returns the roots `engine-wasm/src`,
`manabrew-compat/src`, `phase-ai/src`, `phase-ai/tests`, `phase-llm/src`,
`phase-server/src`, `server-core/src`, `state-codec/tests`, plus two that are
**prose only** and therefore outside the class: `crates/lobby-broker/src/protocol.rs:903`
(a doc comment about `StackEntryDisplay`, which is phase 3's) and
`crates/phase-parser/src/parser/oracle_trigger.rs:17209` (a comment about
`StackEntryKind`). A direct `.controller` sweep over the remaining test roots
(`crates/probe-pin/tests`, `crates/server-core/tests`) returns **nothing at all**.

**Reach gap, declared:** a token sweep misses any file where the type name never
appears — which is the indirect form §4's second write is. **It is therefore not a
population and the scope rule above does not rest on it.** The sweep's only job is
to tell an executor where to look first.

**Replacing round 2's coverage sentence, which claimed more than the re-keying can
deliver** *(BLOCKER 2(b), cycle 2)*. Round 2 wrote: *"the rule is keyed to the
mechanism, so a root this sweep missed is still covered the moment the compiler
names it."* **"Covered" names the remedy, and the mechanism re-keying does not
travel to the remedy.** The true claim, which is strictly stronger because it makes
this section its own precedent:

> A root this sweep missed is still **CLASSIFIED** the moment the compiler names
> it — the classification rules in §3.1 are keyed to the mechanism and to the
> error code, so they decide any root without being told about it in advance.
> **Its ROUTING is not covered**, because routing a site requires a scope path
> that admits its root, and a scope path is a literal entry in a phase's scope
> rule that the orchestrator materializes into `SCOPE_PATHS` at scope-freeze.
> Growing that list is a **charter revision** — it is precisely the act this
> document performs, twice, for `crates/phase-ai/tests/` and
> `crates/state-codec/tests/`. So a newly named root is reported under §3.1's
> **class 6**, with the root named, and is routed only after a revision admits
> it. **A rule keyed to the mechanism closes the classification gap; only a
> revision closes the routing gap. This revision is the evidence, not an
> analogy.**

---

## 3. What this does to the verification plans

### 3.1 The escape rule — re-keyed to the MECHANISM, not to a directory

Round 1 wrote: *"an `E0616` read or raw-write red in
`crates/engine/tests/integration/` at phase 2 is a **phase-1 escape**."* That is
**correct for the directory it names and defective in form**: it is keyed to one
directory string, so it re-arms the identical defect at the next root — which is
exactly how `crates/phase-ai/tests/` and `crates/state-codec/tests/` came to sit
outside every phase in the first place. The same objection applies to the census
bullet at `:277-279` and to round 1's §4 deferral. **All three are re-keyed here.**

`:2260-2263` still holds, for the reason errata **E2a** measured against rustc
1.98.1: in a target that links the lib as an extern crate, a private field reds
**`E0616`** on a field **access** whether that access reads or assigns. What
changes is **whose** escape a red there is.

**The rule, keyed to the mechanism. At phase 2's privatization, a red on
`StackEntry.controller` from ANY module that is not `crate::types::game_state` or
one of its descendants — every separate crate included — classifies as follows,
by error code first, root admission second, and declaration status third:**

1. **`E0616` on a field ACCESS, in a root some phase's scope rule admits, and the
   site is not a declared instrument → a PHASE-1 ESCAPE.** Reported at phase 2,
   **not rewritten there**: `:2287` forbids phase 2 "any accessor semantics or
   narrowing vocabulary (settled in phase 1)", which is precisely the vocabulary a
   rewrite needs. This is the vocabulary phase 2's claim 1 already uses (`:2293`)
   and that phase 3's goal already uses for a phase-2 escape (`:2365`). Reporting
   is not rewriting: it adds no path and no unit to phase 2.
2. **`E0451` — the field named in a struct LITERAL → PHASE 2's OWN CHARTERED
   WORK**, claim 1 and claim 7. E2a's second consequence states this directly:
   *"Phase 2's own scope is the `E0451` population, not the `E0616` one."*
3. **`E0616` on a field access at a DECLARED INSTRUMENT → NOT AN ESCAPE.** The
   rule and its register are below; the per-site disposition is §3.1a's.
4. **A derive-mediated read → NO RED AT ALL, and therefore outside every
   compiler instrument.** See the green-tree correction below.
5. **A destructuring pattern that binds the controller →** phase 2's claim 1
   already classifies it as a read and therefore a phase-1 escape, reported and
   not rewritten (`:2291-2296`). **Its privatization error code is NOT measured by
   this revision** — E2a's table covers accesses and struct literals, not patterns
   — so the compiler at phase 2 is its instrument and the plan reports what it
   gets. The classification does not depend on the code.
6. **`E0616` on a field access in a root NO phase's scope rule admits → NOT a
   phase-1 escape. A NEWLY DISCOVERED ROOT.** *(new in round 3 — BLOCKER 2(a).)*
   See below.

#### Class 3 — the rule and the register, replacing round 2's totality *(BLOCKER 1(a))*

**Round 2 asserted at its `:432-434` that *"This run has exactly one such
declaration"*, repeated it in the deferral entry at its `:803-805` and in §7 at
its `:964-967`. That is FALSE, and round 2 cites the measurement that refutes it
at its own `:530-531`** — which names *"both `Some(announcement.controller)`
sites"*, the very coordinates its `:432-433` says do not exist. All three places
are repaired here. The cardinality is withdrawn and replaced by a rule plus a
register:

> **THE RULE.** A site is a **declared instrument** if and only if **its own
> in-code declaration states that routing it through an accessor destroys the
> instrument.** Not "a site someone thinks should not be routed", and not "a site
> in a test": the declaration must be *at the site or in the register entry that
> names the site*, and must say what routing destroys.
>
> **THE REGISTER.** The authoritative register of declared instruments is
> `BUCKET_A_DECLARED` in
> `crates/engine/tests/integration/stack_entry_controller_classification_census.rs:630`.
> It is a tracked `const`, each member a `(file, line, reason)` triple whose reason
> must carry a ``SHAPE AT THIS COORDINATE: `<fragment>` `` segment; the census's
> regenerability arm *"reads the stored file at the stored line and reds unless the
> fragment is still there. A reason with no such segment reds too — fail-closed,
> so the grammar cannot be escaped by omission"* (census `:625-629`). **A site is
> a declared instrument for phase 2's purposes iff it is a member of that
> register.** Phase 2 does not adjudicate membership and does not add members.
>
> **ITS MEMBERS AT THIS BASE, all three, read at `889a1ffcd`:**
>
> | # | coordinate | shape at the coordinate | why routing destroys it |
> |---|---|---|---|
> | 1 | `crates/phase-ai/src/planner/mod.rs:3168` | `entry.controller.hash(` | the raw payload fold inside `replica_quick_state_hash`; routing it through the `Option`-returning accessor *"would make it fold `Option<PlayerId>`, which is the exact thing this test exists to prove production does NOT do, after which the assertion passes for the wrong reason"* (in-code comment, `:3161-3167`) |
> | 2 | `crates/phase-ai/src/tactical_gate.rs:8441` | `Some(announcement.controller)` | the RHS of `assert_eq!(entry.by_default_controller(), Some(announcement.controller))`; the register's reason states the mechanism is *"the `Some(..)` LITERAL on the RHS, which pins the LHS to `Some` and pins its payload. Replace it with a second `Option`-returning accessor call and `None == None` satisfies the assertion — a fail-open."* |
> | 3 | `crates/phase-ai/src/tactical_gate.rs:8654` | `Some(announcement.controller)` | *"Same reason as the entry above, with the two-state structure VERIFIED AT THIS SITE rather than assumed from it"* |
>
> **THE REGISTER'S OWN REACH, declared, because a register that looks total is
> the defect this class exists to prevent.** `BUCKET_A_DECLARED`'s rustdoc
> (census `:601-614`) scopes it three ways, and all three are reach limits:
> **(α)** *"inside inline `#[cfg(test)]` modules"* — a declared instrument in a
> non-inline test target is outside it; **(β)** *"in walked `src/` roots"* — the
> four `reader_roots()` are `engine/src`, `phase-ai/src`, `manabrew-compat/src`,
> `phase-llm/src` (census `:715-732`), so none of the roots §1 and §2 newly admit
> is walked; **(γ)** *"BUCKET (a) IS A ROUTING-PASS RESIDUE, NOT A TREE
> PROPERTY"* — it records the sites phase 1's routing pass **encountered and had
> to decide about**, not every such site in the tree, and says so in terms: the
> tree-property reading *"is far larger"*. **Direction: fail-open.** A site that
> ought to be a declared instrument and is not in the register classifies as
> class 1 or class 6 and is **reported**, not silently routed — which is the
> honest failure direction, because a report is adjudicable and a silent routing
> is not.
>
> **Narrowed at this base, measured.** `grep -rn "CTRL read\|CTRL write"` over
> `crates/engine/tests`, `crates/phase-ai/tests`, `crates/state-codec` and
> `crates/engine-wasm` returns hits only inside the census module itself
> (**19**, all in that one file). So the newly admitted roots add **no** declared
> instrument at this base, and the register's three members are the whole class
> here. That is an existence-and-absence finding at this base under a tag sweep,
> not a totality: limbs (α)–(γ) still govern.

**Why this matters, in the exact terms round 2 used for one site and owed for
three.** Class 1 says an `E0616` field access at a site that is **not** a declared
instrument is a phase-1 escape. Told there is exactly one declared instrument,
phase 2 reports **two** phase-1 escapes against sites phase 1 deliberately
declared, and phase 1's acceptance is re-opened twice for a non-defect. Both reds
are **certain**, verified rather than inferred:

- `announcement` at `tactical_gate.rs:8441` is bound at `:8397-8402` from
  `announced.state().stack.iter().find(|entry| entry.id == blast).unwrap()`, and at
  `:8654` from the parallel binding at `:8616-8621` over `… .id == charm` — so in
  both cases `announcement: &StackEntry` and `announcement.controller` is a raw
  read of the governed field.
- It is not a `SpellAnnouncement`: that type is
  `pub struct SpellAnnouncement(pub u64)` (`game_state.rs:1370`), a tuple struct
  with no named fields.
- Both sites are inside the `#[cfg(test)] mod tests` opened at
  `tactical_gate.rs:2263`, in `phase-ai` — **a different crate from `engine`** — so
  E2a's *"either, from a `--test` target (a separate crate) → **E0616**"* row
  applies, and so does its `cfg(test)`-module reasoning already applied to
  `engine-wasm`.

**Class 3 is NOT retired by §3.1a.** §3.1a names a repair that, if its contingency
resolves one way, routes all three and empties the register at this base. The class
stays, for two reasons that are independent of that outcome: the register's reach
limbs (α)–(γ) mean a declared instrument can appear in a root no instrument here
has looked at; and §3.1a's contingency may leave sites 2 and 3 declared. **A class
whose register is empty at a base is still the rule that governs the next member.**

#### Class 6 — a red in a root no phase's scope rule admits *(BLOCKER 2(a))*

> **`E0616` on a field access, in a root that no phase's scope rule admits, is NOT
> a phase-1 escape.** It is a **newly discovered root**. Phase 2 reports it with
> **the root named**, and routing it requires a **charter revision** that grows a
> scope path — it cannot be routed by phase 1 (phase 1 has ended and never
> admitted the root), and it cannot be routed by phase 2 (`:2287` bars the
> vocabulary).
>
> **The register of admitted roots** is the union of the phases' scope rules as
> the orchestrator materialized them into frozen `SCOPE_PATHS` — for phase 1, §1's
> four role-admitted entries plus the charter's own list; for phase 2, §2's
> extended list. "Admitted" is decided against that list and not against the role
> clause: a role limits what may be done inside an admitted path and never admits
> one (§1, *"What a role limiter does NOT do"*).
>
> **Why this must be its own class and cannot collapse into class 1.** The two
> labels carry different consequences, and the difference is the one this run has
> already paid for. A **phase-1 escape** says phase 1 had the site in scope and
> missed it — it re-opens phase 1's acceptance for a defect phase 1 committed. A
> **newly discovered root** says phase 1 was *forbidden* to touch the site, so
> there is no phase-1 defect and phase 1's acceptance must not re-open; what is
> defective is the charter's root inventory. Entry 147 recorded exactly this
> distinction as the worse of the two conditions — *"this is not a contradiction
> in the charter — it is a GAP in its root inventory, which is a different and
> worse thing: a contradiction can be resolved by reading, a gap cannot"* — and
> review 19's own LOW made the same point in the general form: *"'no later phase's
> scope has to grow' is a different predicate from 'some phase closes it'."*
> Reporting a root gap as an escape mislabels a charter defect as an executor
> defect, which is the one error that sends the wrong phase back into a loop.
>
> **Classes 1 and 6 are mutually exclusive and jointly exhaustive** over the
> `E0616`-field-access population that is not a declared instrument: every such red
> is in a root that is either admitted (class 1) or not (class 6). There is no
> third case and no default.

**The green-tree proof is over DIRECT FIELD ACCESSES, not over every read, and
round 1 over-claimed.** Round 1 said privatization "reaches **every** unrouted
read"; round 1's §4 deferral asserted an unqualified `E0616`-green-tree proof.
Measured: `StackEntry` is declared `#[derive(Debug, Clone, PartialEq, Eq,
Serialize, Deserialize)]` at `crates/engine/src/types/game_state.rs:21775`, with
`pub controller: PlayerId` at `:21779`. Every one of those six derives expands **in
the declaring module**, where privacy does not bind, so privatization reds **none**
of them. An `assert_eq!(entry_a, entry_b)`, a `format!("{entry:?}")`, or a serde
round-trip in any of these roots reads the field invisibly to the green tree —
`crates/state-codec/tests/integration/full.rs:491` is a live instance.

**Corrected claim:** privatization reaches every unrouted **direct field access**
in these roots, read or assignment, under `E0616`. **Derive-mediated reads are
claim 6(e)'s**, which the charter already provides at `:1234-1244`: claim 1 reports
the type's derive list and attributes each implied read it finds — the serialized
shape to **phase 3's claim 1**, any whole-entry key fold to **claim 7** and
**phase 3's claim 1** — with direction **fail-open for a new one**. This revision
adds no residual; it routes the newly admitted roots' derive-mediated reads to the
residual the charter already carries. `:1106` already obliges claim 1 to report
the derive list, so this is an existing obligation applied to a wider root set, not
a new one.

### 3.1a The three declared instruments — landing phase, repair, arithmetic *(BLOCKER 1(b), new in round 3)*

Round 2 routed phase 2 to *"`BUCKET_A_DECLARED[0]`'s two admissible options"* for
site 1 and named **no** option for sites 2 and 3. The reviewer observed that
round 2's own §4 argument disqualifies the first option for phase 2 and that the
second lands on no phase's list, and proposed **phase 1** with a **payload-level
reader**. The brief directed that the proposal be **evaluated, not adopted**. It
is evaluated below. **Conclusion: sustained. Its cited ΔT1 warrant is wrong and is
replaced. Two measured obstacles the proposal did not name are added, one of which
removes an option the register itself offers.**

#### The two options the register offers for site 1, and what each measures out to

`BUCKET_A_DECLARED[0]` and the in-code protocol step 5 (`planner/mod.rs:3108-3110`)
name *"the recorded design problem and its two admissible options — **expose a
payload-level reader**, or **move this replica into `engine` beside the type**"*.

**Option (b) — move the replica into `engine` — is NOT AVAILABLE to any phase of
this charter, and the reason is a measured workspace fact rather than a scope
argument.** `replica_quick_state_hash` exists only to be asserted byte-equal to
production's `quick_state_hash`, which is `pub fn quick_state_hash` at
`crates/phase-ai/src/planner/mod.rs:385`. A replica placed in `crates/engine/`
cannot see it: **`crates/engine/Cargo.toml`'s `[dev-dependencies]` (`:127-139`)
does not list `phase-ai`**, and `phase-ai` depends on `engine`, so reaching
`quick_state_hash` from an `engine` target requires either adding a reverse
dev-dependency `engine → phase-ai` (a workspace-topology change on no phase's
scope rule) or relocating production's `quick_state_hash` into `engine` (a
production relocation far outside every phase's scope). The register's option (b)
is therefore a *parent-charter* option, not a phase-1-to-4 one. **Recorded here so
no later phase's plan spends a round rediscovering it**, and so the register's own
wording is read as the two-option *design space* it is rather than as two options
a chartered phase may pick from.

**Option (a) — a payload-level reader — is the live route, and it serves all
three sites, which is what makes it a building block rather than a one-off.** The
shared property of the three is not "a digest fold" and not "an assertion RHS": it
is *a destination whose declared behaviour requires observing the **payload**,
because observing the `Option` destroys the instrument*. Site 1 folds the payload;
sites 2 and 3 wrap it in the `Some(..)` literal the register says carries their
declared behaviour. One new member on `impl StackEntry`, returning the bare
`PlayerId`, satisfies all three:

| site | repair | why it preserves the declared behaviour |
|---|---|---|
| 1 — `planner/mod.rs:3168` | `entry.<payload_reader>().hash(&mut hasher);` | folds the identical bytes the raw field folds, so the replica still folds the payload and not the `Option` — the one thing the instrument asserts. Independence is from production's *body*, which is untouched; the replica already reads engine fields (`entry.source_id.hash(..)` at `:3160`), so reading one through a named engine member changes nothing about independence |
| 2 — `tactical_gate.rs:8441` | `assert_eq!(entry.by_default_controller(), Some(announcement.<payload_reader>()));` | the `Some(..)` **literal** on the RHS survives, so the LHS is still pinned to `Some` and its payload still pinned. The register's stated fail-open is *"replace it with a second `Option`-returning accessor call and `None == None` satisfies the assertion"* — a payload reader inside the literal is **not** that, and the fail-open does not arise |
| 3 — `tactical_gate.rs:8654` | identical | the register's reason for site 3 is *"same reason as the entry above"*, so the same repair covers it by the register's own construction |

#### The landing phase is **phase 1**, and the judgement is what makes it so

1. **It is net-new accessor API, and `:2287` puts "any accessor semantics or
   narrowing vocabulary (settled in phase 1)" out of bounds for phase 2.** This is
   round 2's own §4 argument for `replace_controller`, applied unchanged. Phase 2
   cannot create it.
2. **It requires a judgement, and `:2260-2261` says phase 2 carries none** —
   *"This phase carries **zero judgement**: it is one mechanical substitution."*
   The judgement is real and is named in full below. Phase 1 *"carries **all** of
   the task's semantic judgement"* (`:1037`), so it is the only phase that can
   take it.
3. **Phase 1's first scope path already names the surface.** `:1046` is
   `crates/engine/src/types/game_state.rs — the reader API and the write authority
   on impl StackEntry`. A new reader member on `impl StackEntry` is that path's own
   subject matter.
4. **Phase 1 can both create and consume it**, so nothing is left dangling: all
   three call sites are in `crates/phase-ai/src/`, phase 1's scope path `:1068`.
   A reader created in phase 1 with its callers in phase 2 would be dead code for
   a whole phase and would red `-D warnings` on the way through.

**The judgement, stated rather than waved at, because it is the reason this is
phase 1's and not a chore.** Phase 1's **goal** at `:1022-1029` reads: *"Make the
by-default controller readable only through an intention-named,
**`Option<PlayerId>`-returning** accessor family … Every read site therefore
becomes `Option`-shaped here."* A payload-level reader returning a bare `PlayerId`
is an **exception to that sentence**, not an instance of it. So the revision must
authorize the exception explicitly, and it does, narrowly:

> **Authorized exception.** Phase 1 may add **one** `pub` payload-level reader on
> `impl StackEntry`, returning `PlayerId`, whose sole admissible caller class is
> *an instrument whose own declared behaviour requires the payload because
> observing the `Option` destroys it*. Its rustdoc must name that class, name the
> three call sites, and state that any further caller is an adjudication and not a
> routing. It is **not** a general reader and no ordinary read site may use it —
> `:1022-1029`'s "every read site becomes `Option`-shaped" governs everything
> else, unchanged.

**It must NOT be `controller_for_unwidened_representation`, and this is the second
obstacle the proposal did not name.** That function already exists at
`game_state.rs:21893`, is `pub`, and already returns a bare `PlayerId` — so it
looks like a free answer. It is not. Its rustdoc (`:21872-21892`) declares its
caller set and its own disposal: *"every caller is a representation destination
that widens to `Option<PlayerId>` later, and **ALL SEVEN widen in PHASE 3**"*, and
*"**THE ONLY ADMISSIBLE REPAIR OF THIS FUNCTION IS ITS DELETION**, once the last
destination has widened"*, with *"A later phase's plan must enumerate this
function's call sites and account for each."* None of the three sites is a
representation destination and none would widen in phase 3 — widening site 1 is
precisely step 2's defect. An eighth caller of that shape **falsifies that rustdoc
and obstructs the deletion phase 3 is chartered to perform.** So the new member is
a distinct one, and the two rustdocs must cross-reference so neither is read as
the other's overflow.

**Name.** This revision names it **`controller_for_unwidened_instrument`**, by the
same convention and with the same force as the charter's naming of
`replace_controller` at `:1031-1035`: *"this charter names it … and every mention
of that name anywhere in this charter is a decision about the writer's name, never
a reference to existing code."* The phase plan may improve the name; it may not
reuse `controller_for_unwidened_representation`, and it may not spell the member
with an `expect`/`unwrap` on the `Option`-returning accessor — the protocol at
`:3101-3107` refuses that spelling for site 1 by name, and the census's
no-totaling arm reds an after-chained assert-present on a reader-key member absent
a named term-5 warrant.

**Its own phase-3 deferral, stated here so phase 3 inherits it as work and not as
a surprise.** In phase 3 the field itself widens to `Option<PlayerId>`, at which
point a `-> PlayerId` body cannot type-check without a totaling — the same force
`controller_for_unwidened_representation`'s rustdoc records as *"MEASURED:
`E0308`"*. So this member carries a **`DEFERRED(phase 3)`** on its own widening or
deletion, and at that point `BUCKET_A_DECLARED[0]`'s design problem **recurs** as a
phase-3 question, where option (b) (the replica beside the type) becomes the
structural answer if the parent charter admits the topology change. **No new
deferral entry is needed for this**: phase 3's scope rule already names
`crates/phase-ai/src/planner/mod.rs` for *"the direct controller fold and the
whole-entry JSON fold, each with the reach-guard comment this phase adds"*
(`:2436-2437`), and already names `crates/engine/src/types/game_state.rs` for the
field type. Which fold `:2436` denotes is phase 3's plan's question and this
revision does not resolve it.

#### The register bookkeeping the repair forces, and why it is not a second mechanic

Routing site 1 deletes the fragment ``entry.controller.hash(`` that
`BUCKET_A_DECLARED[0]`'s regenerability arm reads at the stored line, so **the
census reds unless the register is updated in the same change.** The repair is the
one the census already provides for: a routed member moves out of
`BUCKET_A_DECLARED` and into `BUCKET_A_ROUTED`, *"the paired positive that stops
'declare all seven' from satisfying the condition degenerately"* (census
`:620-623`), which is keyed *"on the SPELLING and its measured occupancy rather
than on a line"* (`:686-689`). The arm's own accounting (`:3437-3441`) states that
its total is *"a bookkeeping total … not a claim about how many raw occupancies
exist anywhere"*, so moving members between the two lists is the arm working as
designed.

**ΔT1 = 0**, and the warrant is **`:1046` with `:3054-3056`**, not the warrant the
proposal cited. The proposal cited `:3051-3053` — *"the **vocabulary is that
mechanic's API surface**, not a second mechanic — it is the set of narrowings the
accessor's return type admits, and it cannot exist apart from the accessor"*. **A
payload-level reader is not a narrowing the accessor's return type admits**; it
bypasses the return type. Citing `:3051-3053` for it is the same
citation-to-an-adjacent-proposition shape M1 corrects elsewhere in this document,
and it would not have survived the next reader. The warrant that does hold:
`:3054-3056` classes the **write authority** as *"the same encapsulation
mechanic's other half, which is why its name and its body land here"*, and `:1046`
names phase 1's path as *"the reader API and the write authority on `impl
StackEntry`"*. A second reader member on the same `impl`, for the same field, in
the same encapsulation mechanic, lands by that argument exactly as the write
authority does. Under the unit anchor — *one unit = one coherent mechanic
implementable by a single skill-checklist pass* — it is in the same pass. **T1 = 1
is unmoved.**

**ΔT2 = 0, measured.** Every path the repair touches is already a phase-1 path and
already in the landed span:

```
git diff --numstat 85a8d7ee5..889a1ffcd -- \
  crates/engine/src/types/game_state.rs \
  crates/phase-ai/src/planner/mod.rs \
  crates/phase-ai/src/tactical_gate.rs
  ->  313/1  crates/engine/src/types/game_state.rs
      363/1  crates/phase-ai/src/planner/mod.rs
       87/17 crates/phase-ai/src/tactical_gate.rs
  (control: the whole span is 50 rows)
```

and the census module is an integration-test file, excluded outright by the
counting rule. **ΔT2 = 0.**

#### The one contingency, named rather than closed

**Whether `Some(announcement.controller_for_unwidened_instrument())` at sites 2
and 3 trips any census arm — the no-totaling arm, the after-chaining rule, or a
reader-key classification under claim 8 — is a measurement this document cannot
make**, because it needs the census compiled and run and **no cargo command was
run for this document** (§9). The phase plan owes it, and the two outcomes are
both already governed:

- **If it is clean:** all three sites route in phase 1, `BUCKET_A_DECLARED` becomes
  empty at this base with its three members moved to `BUCKET_A_ROUTED`, and
  phase 2 sees **no** class-3 red. Class 3 survives as the rule (§3.1), for the
  register's reach limbs.
- **If an arm reds and no named warrant licenses the spelling:** sites 2 and 3
  **stay declared instruments**, their register entries stand, and phase 2 must be
  told they are not escapes — which is exactly what §3.1's class 3 and §5's
  deferral entry now say, naming all three. Site 1 routes regardless: its register
  entry names the payload reader as admissible in terms.

**This is why BLOCKER 1(a)'s rule-plus-register repair is unconditional and
BLOCKER 1(b)'s is conditional.** (a) is correct under either outcome; (b)'s
contingency changes which members the register holds, not what the rule says. A
revision that had only closed (b) would have left the false totality standing in
three places against whichever outcome obtained.

### 3.2 Phase 1's own interim proof, and the instrument that splits reads from writes

**Phase 1's interim proof is claim 1's pass 2, now partitioned three ways.** The
charter already says pass 2 "runs `--all-targets` over every locally buildable
member, which now reaches `crates/engine/tests/integration/` and the downstream
crates" (`:1090-1091`) and already partitions its error list into reads and
constructions (`:1097-1100`). The revision makes the partition **three**-way:
**reads** (routed here, limb (i)), **raw assignments** (routed here, limb (ii)),
**constructions** (reported and handed to phase 2's claim 7).

**The instrument for the reads-versus-writes split is NOT an error code, and
round 1 implied one it cannot have.** At the pass-2 **rename**, a raw read and a
raw assignment both red **`E0609`** on the same field — the census states this
itself at `:69-70` ("after routing, a surviving raw write on a renamed field is
`E0609`"), and E2a's first consequence makes the general point: *"Reads and writes
are not distinguishable by error code … They are one population at the compiler."*

**So the split's instrument is an INSPECTION STEP on each `E0609` site, named
here so no plan tries to triage by code:**

> For each `E0609` site, read the erroring expression's **syntactic position**: if
> the field access is the **left-hand side of an assignment** (`… .controller =`,
> or a compound-assignment operator), it is limb (ii) and routes through
> `replace_controller()`. Otherwise it is limb (i) and routes through the reader
> set §1 names. The classification is per-site and mechanical; it is not a
> judgement, and it is not an error-code triage.

The **construction** half of the same error list *is* separated by code (`E0560`,
`:1095`), and a pattern by `E0026`/`E0027` (`:2296`) — so pass 2's list splits
three ways by code, and the fourth split (read vs. assignment inside `E0609`) is
the inspection step above.

**Does pass 2 reach `crates/engine-wasm/src/lib.rs`'s `#[cfg(test)]` module on the
host target?** Evidence, from reading committed configuration rather than running
cargo: `engine-wasm` is a workspace member (`Cargo.toml:5`, `members =
["crates/*"]`, and it is **not** in `exclude` at `:9`); `.github/workflows/ci.yml:74`
runs `cargo clippy --locked --workspace --exclude phase-tauri --all-targets … -D
warnings` on the **host**, which type-checks that crate's lib-test target; and
`Tiltfile:304` runs `cargo clippy --all-targets -- -D warnings` over the whole
workspace on the host. A separate job at `ci.yml:833` does the wasm32 check. **So
the mechanism is reached by the instrument the charter already specifies, and no
new leg is needed.** **Labelled honestly: this is an inference from committed
config, not a probe** — though `ci.yml:74` is a green `-D warnings` workspace gate,
which makes it a continuously enforced invariant rather than a reading of intent.
The phase plan confirms it by running pass 2 and stating which targets the error
list covered — which `:1092-1093` already requires, with the **per-target**
obligation at **`:1100-1102`** (*"Both halves are reported per target, because the
declaring file's constructions are visible only on the test target while the
lib-only pass is silent on them"*). *(L2, cycle 2: round 2 cited `:1092-1093` for
the per-target obligation. `:1092-1093` obliges stating that both passes ran, the
`1/1` numstat, and which instrument produced each half; the per-target obligation
is the next sentence. The obligation exists either way, so the engine-wasm
discharge survives; only the citation moves. The sentence spans `:1100-1102`, one
line further than the brief's `:1100-1101`.)*

**The interim proof cannot be better than a receiver-keyed instrument plus a
`DEFERRED(phase 2)` row, and the argument is the census's own.** Claim 6(b)
forbids presenting the rename as a standing detector — it is a one-shot
measurement performed during the plan. Any *standing* instrument over these roots
is source-text-scoped and therefore receiver-keyed, and the census has already
measured that rule's recall against a population whose membership is known
independently: run it over the three `BUCKET_A_DECLARED` coordinates and it finds
**1 of the 3** (census `:88-99`), *"missing BOTH `Some(announcement.controller)`
sites, because `announcement` is not a whitelisted receiver name"* — the census's
own words, and the measurement that refutes round 2's "exactly one declaration".
So:

- **this run's first `DEFERRED(phase 2)` row.** `DEFERRED(phase 2)` is **0** in all
  five matrices, against controls of `DEFERRED(phase 3)` 8/1/2/2/3 and
  `DEFERRED(phase 4)` 2/1/1/4/5. The appearance of exactly one such row is the
  signature that this revision landed; its absence from the next matrix is the
  signal that it did not.
- it is a genuine dependency-seam deferral, not an escape: it is the **same** seam
  `:2260-2263` already describes for the out-of-module read sweep, applied to a
  subset the frozen parenthetical had wrongly placed outside phase 1.

### 3.3 The census: it must change, and the mandated edits are keyed to WHOLE bullets

**The census does not walk these roots, and need not start.** Measured at the
candidate: `reader_roots()` returns exactly four roots, all `src` trees —
`engine/src`, `phase-ai/src`, `manabrew-compat/src`, `phase-llm/src`
(`stack_entry_controller_classification_census.rs:715-732`); the defining-module
key reaches one file (`:734-740`); the writer key reaches those four roots plus
that file. The module states in its own prose that `crates/engine/tests/` is
"outside all four walked roots, so no key here reaches it" (`:311-314`), and that
test roots are **out** on the reader and writer keys by explicit decision.

**Mandatory, comment-only, and keyed to WHOLE BULLETS.** Round 1 ordered a
replacement for a single attribution *clause* while invoking E1's shape as its
warrant and telling the executor not to re-derive. That is under-scoped by its own
criterion: the same bullet carries **two further sentences this revision also
falsifies**, and two more bullets carry a third and a fourth. Keying an edit to a
clause leaves the tracked file still contradicting the governing document — E1's
exact shape, and review 19's MED's exact shape.

**Edit A — the whole "Reads and raw writes in a test root" bullet, census
`:269-319`.** Three things in it are falsified, and all three must change:

- `:277-279` — *"`crates/engine/tests/` carries `StackEntry` **reads** and **raw
  writes**, and the frozen scope admits that root only for this module and its
  `mod` line."* **Both halves are now false:** the frozen scope no longer admits
  that root only for the module and its `mod` line (§1), and the single-directory
  key under-states the class (§2 — `crates/phase-ai/tests/` and
  `crates/state-codec/tests/` carry it too).
- `:280-281` — the attribution *"**reads AND raw writes → phase 2's
  privatization**, NOT phase 3, under **ONE instrument: `E0616`.**"* This is the
  clause round 1 named. The replacement claim is:

  > **routed in phase 1** (charter revision 1, superseding `:1068-1073`); the
  > completeness proof is **phase 2's `E0616` green tree over DIRECT FIELD
  > ACCESSES**, where a surviving red is classified by §3.1 of that revision:
  > an `E0451` construction is phase 2's own work; a **declared instrument** (the
  > register is `BUCKET_A_DECLARED` in this module) is not an escape; a red in a
  > root **no phase's scope rule admits** is a newly discovered root needing a
  > scope revision; anything else is a **phase-1 escape**, reported and not
  > rewritten there. **Derive-mediated reads are outside this proof and are
  > claim 6(e)'s** (charter `:1234-1244`).

- the bullet's **directory key** generally: the class is defined by the
  **mechanism** — a direct field access on a `StackEntry` receiver from outside
  `crate::types::game_state` and its descendants — not by the string
  `crates/engine/tests/`. Re-key it, for the reason §3.1 gives: a path-keyed
  statement re-arms at the next root, and this bullet has now been wrong **three**
  times, the third time by scoping itself to one directory.

**The two superseded drafts stay in place** (`:269-276`): they are the record of
how the error recurred, and this revision adds a third recurrence to that record
rather than erasing it. **This bullet has now been wrong three times by its own
account** — draft one put both halves in phase 3; draft two moved the writes to
phase 2 and left the reads in phase 3, calling itself a split; draft three got the
attribution right for one directory and keyed the class to that directory. **This
revision is the authority for the fourth attribution. The executor must not
re-derive it.**

**Edit B — the whole "writer key's four-root boundary" bullet, census
`:171-187`.** Its closing sentences (`:183-187`) read *"Direction: **fail-open**,
for one named site. Closed by **phase 2's privatization** in the strongest
available way … so phase 2 inherits this coordinate as work it must route rather
than as a hole it must re-find."* **The attribution is falsified by §4: phase 1
routes `engine-wasm/src/lib.rs:4323`.** The replacement claim is:

> Direction: **fail-open**, for one named site. **Routed in phase 1** (charter
> revision 1, superseding `:1068-1071`, whose "constructions only" statement was
> false for this crate). Phase 2's privatization remains the **completeness
> proof** — once the field is private an out-of-crate assignment cannot compile
> even from a `cfg(test)` module — and a surviving red there is a **phase-1
> escape**, reported not rewritten.

Note that `:419-422` of the same file already puts this coordinate in **one class**
with `cr733_resolved_stack_push.rs:230` (*"joins the separate-crate half as an
**access** rather than a construction, `E0616`, exactly as
`engine-wasm/src/lib.rs:4323` does"*). That sentence is **correct and stays** — it
is the measurement that forced §4. Only the *attribution* sentences change.

**Edit C — a reach declaration inside the SAME bullet, census `:171-187`**
*(new in round 3 — M2, cycle 2)*. Round 2's Edit B changed *"only the attribution
sentences"*, which is **under-scoped by §3.3's own criterion** — the criterion that
justified keying Edit A to a whole bullet rather than to a clause (`:553-559`).
Measured, the bullet's opening claim is *"**The writer key's four-root boundary,
measured rather than assumed**"* (`:171`), and the measurement it rests on is
*"the same receiver-whitelist-plus-index rule was run over the **`src`** of **all
thirteen** non-walked workspace crates"* (`:175-177`). **That sweep's reach
excludes every non-walked crate's test tree, and the bullet declares no such
reach.** Nothing in it is falsified — no raw assignment was found in any non-walked
crate's `tests/` — so this is not an attribution repair; the defect is an
**undeclared reach in a tracked file**, which is exactly the condition §3.3 uses to
justify a whole-bullet edit. Round 2 routed this repair to Edit A (its `:768-769`),
but Edit A is a different bullet about a different key and a different root and
cannot carry it. Mandated, in the same form §2 declares its own token sweep's gap:

> **Reach of this measurement, declared:** the sweep covered the **`src`** of the
> thirteen non-walked crates and **not their test trees**, so a raw assignment in
> a non-walked crate's `tests/` is outside it — the `crates/phase-ai/tests/` and
> `crates/state-codec/tests/` roots charter revision 1 §2 admits are two such
> trees. **Direction: fail-open.** Closed by **phase 2's `E0616` green tree over
> direct field accesses**, which binds in a test target of any crate.

**Edits A, B and C are prose in the module header. No key is added, no arm
changes, no assertion moves.** That keeps ΔT1 = 0 (§6) and adds no verification
leg. **The register bookkeeping §3.1a forces is separate** — it edits two `const`
lists, not prose — and its ΔT1 = 0 argument is made there on its own warrant.

**Extending the walk is permitted, not required, and the revision declines to
require it.** Claim 6(a) makes the test axis "in or out by an explicit decision,
on every key … never by omission" — the decision is the plan's, so extension is
available. It should not be mandated: (a) phase 2's **claim 5** (`:2312-2321`) is
chartered to *report* that axis per key, and flipping it inside phase 1 pre-empts a
chartered claim; (b) extension buys only the 1-of-3-recall receiver rule, not
completeness; (c) extension makes every routed test-root site a reader-key member,
each then owing a classification from claim 8's closed vocabulary under claim 6(c)
— real per-site judgement across these roots, bought at the price above. What
phase 1 owes is that the decision is **stated per key**, which the census already
does. **So: Edits A, B and C are the floor and the expected shape; a walk extension
is an adjudicated option the phase plan may take with the costs above named.**

### 3.4 Verification-plan bullets otherwise unchanged

M1/M2/M3 per key, the term-5 `5-P` roster and its tripwires, the claim-7
cache-key differential, `check-protocol-version.mjs` unchanged and green, no
TypeScript surface, coverage unmoved: **all unchanged**. The clippy leg already
covers these roots' units — review 19's completion gate shows the `integration`
unit genuinely re-checked at 343s with `Checking phase-engine v0.119.0` present,
and `integration_2` / `integration_5` linted at content byte-identical — and
`Tiltfile:304` / `ci.yml:74` lint the whole workspace `--all-targets`, which is
where `engine-wasm`, `phase-ai/tests` and `state-codec/tests` are already covered.
**So the revision adds no verification leg, only rows.**

---

## 4. The raw writes — there are **two**, and the writer key has **three** gaps

### Site 1 — `crates/engine/tests/integration/cr733_resolved_stack_push.rs:230`

`stranger.entry.controller = PlayerId(99);` on a `ResolvedStackPushCommand`'s
`pub entry: Box<StackEntry>` (`crates/engine/src/types/resolved_commands.rs:1377`).
Confirmed by reading the line. The same file reads the field at `:141`
(`assert_eq!(push.entry.controller, landed.controller);` — limb (i)).

### Site 2 — `crates/engine-wasm/src/lib.rs:4323`

`entry.controller = PlayerId(0);` where `entry` is bound at `:4318-4321` from
`state.stack.front_mut().expect("legacy Ready has a stack entry")` and is
therefore `&mut StackEntry`. Inside `#[cfg(test)] mod
restored_card_db_requirements_tests`, a legacy-state fixture builder.

**This is the indirect form every text instrument in this run has missed**: the
receiver is a local named `entry`, the `StackEntry` type name appears nowhere on
the assignment line, and `\.entry\.controller` does not match it. It was found by
the census's own all-crates sweep, which is why it is declared in a tracked file
and not a new discovery.

### Both are in phase 1's class, and phase 2 structurally cannot take either

`replace_controller()` is net-new API that **this phase creates** (`:1031-1035`);
`:2287` puts "any accessor semantics or narrowing vocabulary (settled in phase 1)"
out of bounds for phase 2. Routing a raw assignment requires naming phase 1's
write authority, so no phase but phase 1 can do it. Independently, phase 1's claim
6(a) writer key states that "a write that bypasses the authority **reds**" — both
sites are exactly that, and their only exemption today is the writer key's root
boundary. Limb (ii) of §1 is therefore not an extension of phase 1's class; it is
that class's own text applied to sites the frozen scope had excluded by root.

**The tracked census already puts the two in ONE class** (`:419-422`), hands both
to phase 2, and — before this revision — had no way to notice that `:2287` bars
phase 2 from the vocabulary a routing needs. **Round 1 routed one member of that
class in phase 1 and left its sibling asserted as phase 2's work in a tracked
file.** §3.3's Edit B is the repair.

**L1's alternative, closed rather than left to impossibility.** Phase 2 *could* in
principle convert an assignment into a **reconstruction** through its own
constructor, without naming phase 1's accessor vocabulary. Three independent
reasons it is not available:

1. **It is a judgement, and `:2260` says phase 2 carries none.** A reconstruction
   must decide what the entry's other three fields (`id`, `source_id`, `kind`)
   become. `:2260-2261` reads *"This phase carries **zero judgement**: it is one
   mechanical substitution."*
2. **It introduces expressions claim 3's equivalence check must then admit.**
   Claim 3 (`:2305-2308`) requires *"a scripted equivalence check over the diff —
   every rewritten site passes the same expression in the same argument position …
   this diff contains no expression that was not already present."* A
   reconstruction introduces the constructor call, the `Box::new`, and three field
   expressions that were not present. Admitting them means weakening claim 3 or
   exempting the site — either of which is a charter change, i.e. the thing a
   revision is for.
3. **The cheap reconstruction is illegal anyway.** `StackEntry { controller:
   PlayerId(99), ..*stranger.entry }` names a private field across a privacy
   boundary (`E0451`), and **phase 2's** claim 2 (`:2301-2304`) already holds that
   `..base` "is illegal across a privacy boundary regardless of constructor shape".
   So the only reconstruction available is the maximal one, which is reason 2 at
   its worst.

Reason 1 alone is sufficient; the other two make the boundary testable rather than
asserted.

### The one judgement call the revision creates, left to the phase plan

The writer key's single admissible classification is the **kind-warranted write** —
CR 901.10b's planar handoff. Neither new site is a planar handoff: `cr733:230`
assigns `PlayerId(99)` to a "stranger" entry, and `engine-wasm:4323` seats a
legacy fixture at `PlayerId(0)`. Routing them yields routed call sites with **no
call-site kind guard**. That is not new: round 16 measured 8 routed call sites of
which exactly **one** (`game/planechase.rs:769`) carries a call-site kind guard,
and the other seven are already `DEFERRED(phase 4)`. Routing these adds members to
an already-deferred class. **Whether to route each site or to reshape the fixture
is the phase plan's to adjudicate; the revision requires only that no raw
assignment on the governed field survive phase 1 in these roots.**

### The declared fail-open on writer-key receiver-spelling recall **survives this revision unchanged, and must not be withdrawn**

The declaration (census `:57-70`; round-16 matrix Row 2's hostile fixtures) is:

> "That conjunct is a finite receiver-name whitelist plus an index/chain rule, so
> a future `se.controller = p;` or `victim.controller = p;` on a `StackEntry`
> receiver **in a walked root** would **not** red this census. … Direction:
> **fail-open.** Closed by **phase 2's privatization** … Inside phase 1 the
> partial instrument is the compiler: after routing, a surviving raw write on a
> renamed field is `E0609`."

Three reasons it survives:

1. **Its scope clause is "in a walked root"**, and the revision changes no walked
   root (§3.3). The declaration stays literally true as written. If the plan takes
   the optional walk extension, the gap's *surface* widens with the roots while its
   direction and closure are unchanged — so the declaration still stands, with one
   more root named.
2. **Its closure argument is untouched.** Privatization still reds every raw
   assignment outside `crate::types::game_state` and its descendants under
   `E0616`, measured against rustc 1.98.1 in errata E2a. Who *routes* a site is a
   different question from what *eventually closes the recall gap*, and this
   revision moves only the first.
3. **It is a RECALL gap, and the two new sites are REACH gaps of two DIFFERENT
   keys.** Conflating them would withdraw a declaration on the strength of a
   finding about a different gap.

**The enumeration, corrected from round 1's two to THREE.** Round 1 wrote "the
`cr733` site is the other one", implying two gaps. There are three, each declared
separately in the tracked census because each closes differently:

| # | gap | kind | what it misses | declared at |
|---|---|---|---|---|
| 1 | writer key's **receiver-spelling** recall | **recall** | `se.controller = p;` / `victim.controller = p;` on a `StackEntry` receiver **inside a walked root** | census `:57-70` |
| 2 | writer key's **test-root** boundary | **reach** | `crates/engine/tests/` is outside all four walked roots — `cr733:230` | census `:269-319` (esp. `:277-279`, `:311-314`) |
| 3 | writer key's **four-root** boundary | **reach** | a raw assignment in a crate the key does not walk — `engine-wasm/src/lib.rs:4323` | census `:171-187` |

`engine-wasm/src` falls into gap **3** because it is not a walked root — not
because `entry` evades the receiver whitelist. (Indeed the census's all-crates
`src` sweep *did* match it, which is how it is declared at all.) And gaps 2 and 3
each have a **further** reach gap of their own that this revision's §2 exposes:
gap 2's bullet scopes itself to `crates/engine/tests/` (census `:277-279`, `:301`,
`:313`), and gap 3's sweep covered the **`src`** of the non-walked crates
(census `:175-177`) — so neither reaches `crates/phase-ai/tests/` or
`crates/state-codec/tests/`. **§3.3's Edit A re-keys gap 2 to the mechanism, which
covers both; §3.3's Edit C declares gap 3's reach in gap 3's own bullet,** since
Edit A cannot carry a declaration about a different key, a different root and a
different sweep.

**What WOULD force withdrawal, stated so the boundary is testable:** any claim
that phase 1's own *standing* instruments **close** the test-root or non-walked-crate
write population. They do not, and the revision makes no such claim — §3.2's
`DEFERRED(phase 2)` row is the honest form.

---

## 5. Phase 1's deferral list — **amended, one entry added**

Nothing is **removed**. The population was never deferral-listed: `DEFERRED(phase
2)` is 0 in all five matrices, so no entry covered it and none is retired. Every
existing entry at **`:2214-2242`** stands verbatim (`:2212` is the `### Deferrals`
heading and `:2213` is blank — round 1 cited the heading as an entry), including
"Every construction-site rewrite, **including the literals inside the type's
declaring file that privacy never binds** → **phase 2**" (`:2217-2219`), which the
§1 negative limb now also governs inside the newly admitted roots.

**Added entry — insert after the construction-site deferral at `:2217-2219`:**

```
- The **standing completeness proof** for the routed read and raw-assignment
  population in every root this phase's scope rule admits by role → **phase 2**.
  Phase 1 routes every such site (scope rule, limbs (i)-(ii), per charter
  revision 1) and intentionally omits a standing detector over those roots: the
  census's keys do not walk them, and any source-text instrument there is the
  receiver-keyed rule whose recall is measured at 1 of 3 on a population
  independently known. The proof is phase 2's **`E0616` green tree over DIRECT
  FIELD ACCESSES** (errata E2a) — the same 1→2 seam `:2260-2263` describes for the
  out-of-module read sweep. **Derive-mediated reads are outside this proof and are
  claim 6(e)'s** (`:1234-1244`). Carried in phase 1's matrix as **the run's first
  `DEFERRED(phase 2)` row**, with the landing phase named.

  At phase 2, a surviving `E0616` field-access red is classified by charter
  revision 1 §3.1 and is a **phase-1 escape — reported, not rewritten — only when
  it is in a root some phase's scope rule admits AND is not a declared
  instrument.** Three reds are not escapes:
  - an **`E0451`** construction, which is phase 2's own chartered work;
  - a **declared instrument** — a site whose own in-code declaration states that
    routing it destroys the instrument. **The authoritative register is
    `BUCKET_A_DECLARED` in
    `crates/engine/tests/integration/stack_entry_controller_classification_census.rs`,
    whose members at this base are `phase-ai/src/planner/mod.rs:3168`,
    `phase-ai/src/tactical_gate.rs:8441` and `phase-ai/src/tactical_gate.rs:8654`.**
    The register is line-keyed and regenerability-checked, and declares its own
    reach (inline `#[cfg(test)]` modules, in walked `src/` roots, encountered by
    phase 1's routing pass — fail-open outside that). Phase 2 reads the register;
    it does not adjudicate membership. Charter revision 1 §3.1a names each
    member's landing phase (**phase 1**) and repair, and whether the register is
    empty at phase 2 depends on §3.1a's named contingency — **so phase 2 reads the
    register as it stands at its own base and does not assume a cardinality.**
  - a red in a root **NO phase's scope rule admits**, which is a **newly
    discovered root**: reported with the root named, not attributed to phase 1,
    and routable only after a charter revision grows a scope path. A mechanism-keyed
    classification travels to a new root; a **routing** does not, because routing
    needs a scope path.
```

**The entry is keyed to the mechanism and to "every root this phase's scope rule
admits by role", not to a directory string** — the same re-keying §3.1 applies to
the escape rule and §3.3 applies to the census, and for the same reason: a
path-keyed deferral re-arms at the next root. **And its escape clause is keyed to
the register rather than to a count**, for the reason §3.1 gives: round 2's "the
one such declaration" was false of its own cited measurement, and a cardinality in
a deferral entry is a cardinality an executor will act on.

**Deliberately NOT added, so it is not re-litigated:**

- the newly routed writes' missing **call-site kind guard**. The existing entry
  "the **exhaustive kind match inside the write authority this phase creates** →
  **phase 4**" (`:2229-2231`) together with round-16 Row 2's standing
  `DEFERRED(phase 4)` for the seven unguarded call sites already covers it. More
  members of an already-deferred class need no new entry.
- the **phase-3 widening or deletion of the payload-level reader** §3.1a
  authorizes. Phase 3's scope rule already names both files it would touch —
  `crates/engine/src/types/game_state.rs` for the field type and
  `crates/phase-ai/src/planner/mod.rs:2436-2437` for *"the direct controller fold
  and the whole-entry JSON fold, each with the reach-guard comment this phase
  adds"* — so the obligation lands inside an existing scope entry and an existing
  claim. The reader's own rustdoc carries the `DEFERRED(phase 3)`, which is the
  form `controller_for_unwidened_representation` already uses (`:21872-21892`).

**Phase 2's deferral list is NOT amended.** §2 grows its scope by paths within a
work class it already carries; it omits nothing new. §3.1's classes 3 and 6 add
**reporting** obligations, and reporting is not work phase 2 omits.

---

## 6. Recursive phase-fit check — **re-derived for the round-3 scope**

Counting rule, from `/engine-implementer` §T1/T2 (SKILL.md `:55-56`) and applied as
charter §6 applies it uniformly: **T1 fires at ≥2 units**; **T2 fires at ≥13 scope
paths**, with test fixtures and uncommitted/regenerated pipeline data excluded
outright, committed generated artifacts and translation mirrors grouped with their
authored source, and directory entries expanded before grouping. **Only the
conjunction fires**; T2 alone never triggers a split (`:3035`).

**Neither round 2's figures nor the reviewer's concurrence with them is
inherited.** The reviewer concurred with every cell of round 2's table; each cell
is re-derived below and each is stated as moved or unmoved.

### Phase 1 — T1: **1 unit. Does not fire.** Unmoved.

Charter §6 (`:3037-3056`) enumerates phase 1's content, and the T2 table's own
phase-1 row (`:2961`) records the verdict. §6 argues one unit from lockstep: the
by-default reader API, the write authority, the in-module routing, the
live-controller authorities' widening with their callers, the read rewrites, the
narrowing vocabulary with every member's classification, the three-key census, and
the cache-key differential assertion. Measured against **every** added-content
item in this revision, round 3's items marked:

| added by this revision | §6's own classification | ΔT1 |
|---|---|---|
| limb (i) — reads routed in more roots (`engine/tests/integration/`, `phase-ai/tests/`) | "**The read rewrites are that mechanic's call sites**" (`:3050`) | 0 |
| limb (ii) — two raw assignments routed through `replace_controller()` (`cr733:230`, `engine-wasm:4323`) | "the write authority is the **same encapsulation mechanic's other half**" (`:3054-3056`) | 0 |
| limb (iii) — `Option`-shaped call-site consequences | the widening's call sites; the same mechanic, and **22 of them already landed in the candidate** | 0 |
| §1's reader-set naming (four `pub` authorities instead of a closed pair) | the vocabulary **is** that mechanic's API surface, "not a second mechanic" (`:3051-3053`) | 0 |
| the conditional visibility widening of `resolving_object_controller` / `announcement_window_controller` | same — both are members of the lockstep set claim 2 enumerates (`:1111-1115`); a visibility change is not a mechanic | 0 |
| **(round 3)** §3.1a's payload-level reader on `impl StackEntry`, and its three routed call sites | `:1046` names phase 1's path as "**the reader API and the write authority on `impl StackEntry`**", and `:3054-3056` classes the write authority as "the same encapsulation mechanic's other half, which is why its name and its body land here" — a second reader member on the same `impl`, for the same field, lands by that argument. **Not** `:3051-3053`: a payload reader is not a narrowing the accessor's return type admits, and citing that line for it would be a citation to an adjacent proposition | 0 |
| **(round 3)** the `BUCKET_A_DECLARED` → `BUCKET_A_ROUTED` bookkeeping the routing forces | "the census and the cache-key assertion are that mechanic's **discriminating tests**" (`:3053-3054`); `BUCKET_A_ROUTED` exists as that arm's paired positive for exactly this transition (census `:682-689`), and the arm's own accounting calls its total "a bookkeeping total" (`:3437-3441`) | 0 |
| §3.3's census Edits A and B, and **(round 3)** Edit C | same `:3053-3054` warrant; comment-only prose in an instrument phase 1 already owns | 0 |
| §3.2's inspection step for reads-vs-assignments | a classification step inside claim 1's existing measurement, which `:1097-1100` already partitions | 0 |
| **(round 3)** §3.1's class-3 rule-plus-register and class 6 | **reporting** rules consumed at phase 2; they add no mechanic, no pipeline and no API to phase 1 | 0 |

No new mechanic and no new pipeline. **One** net-new `pub` member on `impl
StackEntry`, inside the encapsulation mechanic phase 1 already is. **T1 = 1.**

*Citation repaired (L3, cycle 1).* Round 1's census row cited `:3058` — *"The two
added census keys are keys of the same instrument, which T1 never counts"* — which
is about added **keys**, and these edits add none. The on-point warrant is
`:3053-3054`, which classes the census itself as the mechanic's discriminating
test. `:3058-3059` then supports the conclusion **a fortiori**: if adding a key to
that instrument does not count, editing its prose cannot.

### Phase 1 — T2: **46 production paths. Fires. ΔT2 = +1 against the charter base, 0 against round 2.**

Phase 1's charter cell is a floor (`≥17`) whose exact cardinality is claim 1's
two-pass compiler measurement, which returned **45** production paths at
`85a8d7ee5` (`:3009-3011`). Measured against this revision's additions:

| newly admitted | counting-rule treatment | ΔT2 |
|---|---|---|
| `crates/engine/tests/integration/` | every member is an integration-test file, excluded outright — the same exclusion charter §6 applies in its own phase-2 row ("**~84** (55 integration-test files excluded by the rule)", the T2 table at `:2962`; the prose at `:3017-3021`) | 0 |
| `crates/phase-ai/tests/` | same exclusion | 0 |
| `crates/state-codec/tests/` | same exclusion | 0 |
| **`crates/engine-wasm/src/lib.rs`** | a **lib source** file: not a test fixture, not regenerated pipeline data, no generated artifact or translation mirror to group with → **counts as one path** | **+1** |
| the conditional visibility widening (`game/stack.rs`, `game/derived_views.rs`) | both already changed under phase 1's existing paths `:1052-1054` / `:1055-1062` | 0 |
| **(round 3)** `crates/engine/src/types/game_state.rs` — the payload reader's body | phase 1's **first** scope path (`:1046`), and `313/1` in the landed span | 0 |
| **(round 3)** `crates/phase-ai/src/planner/mod.rs`, `crates/phase-ai/src/tactical_gate.rs` — the three routed sites | both inside phase 1's existing scope path `crates/phase-ai/src/` (`:1068`), and both already in the landed span (`363/1` and `87/17`) | 0 |
| **(round 3)** the census module's register edits | integration-test file, excluded outright | 0 |

Measured control that `engine-wasm` is genuinely **new** to phase 1's count, and
that round 3's three files are genuinely **not**:

```
git diff --numstat 85a8d7ee5..889a1ffcd -- crates/engine-wasm crates/phase-ai/tests crates/state-codec
  ->  no rows, exit 0
git diff --numstat 85a8d7ee5..889a1ffcd -- crates/engine/src/types/game_state.rs \
      crates/phase-ai/src/planner/mod.rs crates/phase-ai/src/tactical_gate.rs
  ->  313/1, 363/1, 87/17   (control: the whole span is 50 rows)
```

and claim 1's measurement enumerated the **reader** set, in which a write-only file
does not appear.

**T2 = 46. It fires** — as it does under every value in the floor's bracket, and
the verdict is insensitive to whether claim 1's own re-measurement returns 45 or
46. **Unmoved from round 2.**

### Phase 2 — T1: **1 unit. T2: ≈84. ΔT2 = 0.** Verdict unmoved.

| | measured | note |
|---|---|---|
| T1 | **1** | charter table `:2962`; §6 `:3077-3080`: "One substitution, mechanically checkable, introducing no expression that was not already present. One unit." §2 adds **paths within that one substitution**, not a second mechanic. §3.1's now **six**-way classification of the `E0616` wall is a **reporting** rule — reporting is not rewriting and introduces no expression — so claim 3 is undisturbed. Class 6's escalation route is a *report*, not work phase 2 performs. |
| T2 | **≈84** | §2's new roots (`crates/phase-ai/tests/`, `crates/state-codec/tests/`) are integration-test files, excluded outright by the same rule that already excludes 55 of them from this cell (`:2962`, `:3017-3021`). `crates/engine-wasm/src/lib.rs` is **already** counted here: `:3017-3021` names `engine-wasm` among the construction crates contributing to this figure. |
| ΔT2 | **0** | round 3 adds no path to phase 2: §3.1a moves work **out** of phase 2's wall and into phase 1, and class 6 adds a reporting obligation with no path. |
| conjunction | **fails (T1)** | unchanged |

### Phases 3 and 4 — unchanged, and round 3's one new phase-3 obligation adds no path

Phase 3: T1 = **3–5 — fires**, T2 = **11** (`:3001`, correcting the T2 table's
**8** at `:2963`). Phase 4: T1 = **4 — fires**, T2 = **8** (`:3031-3032`, table
`:2964`). **These two phases are the mirror image of phases 1 and 2: they fire T1
and fail T2**, so their conjunction fails on T2 — and 11 and 8 both sit below the
≥13 threshold with a margin, not on a tie (`:3032-3033`).

**Phase 3 gains no population from this revision:** the reads phase 3's widening
owns are those privatization **cannot** red — inside `crate::types::game_state`
and its descendants, under `E0308` (census `:297-302`) — and that set does not
intersect any root §1 or §2 admits. The one new population this revision *does*
route toward phase 3 is **derive-mediated reads** (§3.1), and the charter already
attributes those to **phase 3's claim 1** at `:1234-1244`, so no cell moves.

**Round 3's one new phase-3 obligation — the payload reader's widening or deletion
— adds no path and no unit either.** Both its files are already phase-3 scope
entries: `crates/engine/src/types/game_state.rs` (the field type and serde
attributes) and `crates/phase-ai/src/planner/mod.rs` (`:2436-2437`, "the direct
controller fold and the whole-entry JSON fold"). ΔT1 = 0: a second function whose
`-> PlayerId` body reds under the widened field is a member of the widening
mechanic phase 3 already is, exactly as `controller_for_unwidened_representation`
is. **ΔT2 = 0, and the verdict is insensitive regardless** — phase 3 fails T2 at
11 with a two-path margin to the threshold, so even a hypothetical +1 leaves the
conjunction failing.

### Verdict

| phase | T1 (units) | T2 (production paths) | conjunction | moved by round 3? |
|---|---|---|---|---|
| **1** — route reads | **1** — no | **46** — **fires** | **fails (T1)** | no |
| **2** — privatize | **1** — no | **≈84** — **fires** | **fails (T1)** | no |
| 3 — widen | 3–5 — **fires** | 11 — no | fails (T2) | no |
| 4 — invariants + bump | 4 — **fires** | 8 — no | fails (T2) | no |

**No split. No re-partition. No cell moves, and every cell is re-derived rather
than inherited.** Phases 1 and 2 fail on T1; phases 3 and 4 fail on T2. This
reproduces the charter's own table (`:2959-2964`) with the two cells round 6
corrected (`:3001` for phase 3's T2, `:3009-3011` for phase 1's exact cardinality),
and §6's no-second-level-firing note (`:3082-3084`) is undisturbed. **T2 alone
never triggers a split** (`:3035`), which is what keeps phase 1's +1 from
mattering.

---

## 7. What this revision does NOT change

- **Phase 2's goal, its out-of-bounds list, and its claims' TEXT.** **`:2250-2268`**
  (goal, including `:2260-2263`'s green-tree claim; the goal's closing sentence
  runs to `:2268` — *(L3, cycle 2: round 2 cited `:2250-2267`)*) and `:2286-2287`
  (out of bounds — accessor semantics and narrowing vocabulary stay out) stand
  **verbatim**. Every numbered claim's text stands verbatim. The `crates/phase-llm`
  measurement clause at `:2281-2285` stands verbatim.
  **But two things about phase 2 do change, and "verbatim" must be said in the
  same breath as them** (round 1 said the first without the second):
  1. **Its scope rule grows** — `:2274-2278` and `:2279-2280`, per §2.
     `crates/engine/tests/integration/` remains admitted for **construction
     sites**; `crates/phase-ai/tests/` and `crates/state-codec/tests/` are added
     on the same role.
  2. **Its claim 1 is BROADENED in obligation, not in text.** Claim 1's text
     already carries the phase-1-escape vocabulary for destructuring patterns
     (`:2291-2296`). §3.1 extends the **population** that vocabulary applies to,
     and adds **two classes claim 1's text does not mention** — the
     **declared instrument** (class 3, with `BUCKET_A_DECLARED` as its register)
     and the **newly discovered root** (class 6) — neither of which phase 2 may
     mis-report as a phase-1 escape. Phase 2 must be briefed on §3.1 and §3.1a
     even though claim 1's words are unchanged.
  Claim 5 keeps its chartered job of reporting the test axis per key. Phase 2's
  T1 = 1 / T2 ≈ 84 row is unmoved (§6).
- **Phase 3's and phase 4's goals, scope rules, claims, verification plans and
  deferral lists.** Untouched. §3.1a's payload reader lands one obligation inside
  phase 3's **existing** scope entries and existing claim; it edits no phase-3
  text (§6).
- **The run's phase ordering and its 1→2→3→4 linearization.**
- **The accepted-chain commits.** Nothing is reverted, re-done or re-based. The 22
  landed `Some(..)` lines in `spell_controller_is_derived.rs` and
  `context_ref_slot_hygiene.rs` are **ratified** by §1, not rewritten — and §1's
  corrected reader set is what makes that ratification coherent, since those lines
  call `stack_object_controller`, the authority round 1's limb (i) omitted.
  Multi-agent safety: this document edits no code and no existing artifact.
- **The three DECLARED INSTRUMENTS are not routed by phase 2, and round 2's
  single-site version of this bullet is replaced.** Round 2 said only
  *"`crates/phase-ai/src/planner/mod.rs:3168` stays unrouted"*. There are **three**
  register members — `planner/mod.rs:3168`, `tactical_gate.rs:8441`,
  `tactical_gate.rs:8654` — and the correct statement is per-member and
  phase-keyed:
  - **None of the three is phase 2's to route.** Each is a declared instrument
    under §3.1's class 3; §1's negative limb and class 3 both put routing them out
    of phase 2's bounds, and `:2287` would bar the vocabulary regardless. Phase 2
    reporting any of them as a phase-1 escape is a defect in phase 2's report.
  - **All three are phase 1's to repair, by the single payload-level reader
    §3.1a authorizes**, whose landing phase, warrant and arithmetic are derived
    there. Routing any of them through the `Option`-returning accessor, or through
    an `expect`/`unwrap` on it, remains a **defect, not compliance** — that is what
    the register's reasons and `planner/mod.rs:3092-3113` forbid, and the payload
    reader is admissible precisely because it is neither.
  - **Whether sites 2 and 3 end up routed or stay declared is §3.1a's named
    contingency**, and phase 2 reads the register as it stands at phase 2's own
    base rather than assuming either outcome.
- **`phase-charter-errata` E1, E2 and E2a.** E1's governing spelling stays
  `CR 603.7d-f` with the ASCII hyphen; E2's holding — that A2's module-scope
  statement is correct and governing, and that the charter was right where the
  census disagreed — stays intact; E2a's rustc-measured error-code table is
  untouched and is this revision's warrant throughout. **The errata file is not
  edited.**
- **The frozen charter itself.** Not edited. It stays frozen; this document governs
  where it disagrees — at `:1068-1071`, `:1072-1073`, `:2274-2278`, `:2279-2280`,
  and phase 1's deferral list. Phase 1's **goal** at `:1022-1029` is not edited
  either; §3.1a authorizes one narrow, named exception to its
  "every read site becomes `Option`-shaped" sentence and leaves the sentence
  governing everything else.
- **`phase-charter-revision-1` and `phase-charter-revision-1-round-2`.** Neither is
  edited. Both remain the record of their rounds; this file supersedes them.
- **No cardinality is adopted.** Neither review 19's 57 nor Entry 145's floor of
  12-in-8-files is carried into any scope statement, matrix row or plan premise.
  Phase 1's plan sizes this from claim 1's pass 2. The three register members are a
  **register**, declared and reach-bounded, not a population.

---

## 8. Measurement provenance

Everything factual above, with its instrument, so a reader can re-run rather than
trust. All code reads are at `889a1ffcd` in
`/home/rajah/git/phase/.claude/worktrees/onstack-3a`. Round-3 rows are marked.

| claim | instrument | result |
|---|---|---|
| **(r3)** the declared-instrument register has **THREE** members | read `BUCKET_A_DECLARED`, census `:630-680` | `phase-ai/src/planner/mod.rs:3168`; `phase-ai/src/tactical_gate.rs:8441`; `phase-ai/src/tactical_gate.rs:8654` |
| **(r3)** sites 2 and 3 have `StackEntry` receivers, so their `E0616` at phase 2 is certain | read `tactical_gate.rs:8397-8402` and `:8616-8621` (the `announcement` bindings), then `:8441` and `:8654` | both bindings are `announced.state().stack.iter().find(..).unwrap()` → `&StackEntry`; both sites are `assert_eq!(entry.by_default_controller(), Some(announcement.controller))` |
| **(r3)** `announcement` is not a `SpellAnnouncement` | read `crates/engine/src/types/game_state.rs:1370` | `pub struct SpellAnnouncement(pub u64);` — a tuple struct with no named fields |
| **(r3)** both sites are in a separate crate's `cfg(test)` module | read `tactical_gate.rs:2263` | `#[cfg(test)] mod tests {` — in `phase-ai`, not `engine` |
| **(r3)** the register's regenerability arm is line-keyed and fail-closed | read census `:625-629` | "the regenerability arm reads the stored file at the stored line and reds unless the fragment is still there. A reason with no such segment reds too — fail-closed" |
| **(r3)** the register's three reach limbs | read census `:601-614` | "inside inline `#[cfg(test)]` modules"; "in walked `src/` roots"; "BUCKET (a) IS A ROUTING-PASS RESIDUE, NOT A TREE PROPERTY … it is far larger" |
| **(r3)** the newly admitted roots add no declared instrument at this base | `grep -rn "CTRL read\|CTRL write"` over `crates/engine/tests`, `crates/phase-ai/tests`, `crates/state-codec`, `crates/engine-wasm` | **19** hits, all in `stack_entry_controller_classification_census.rs`; none elsewhere |
| **(r3)** register option (b) — "move this replica into `engine`" — needs a workspace-topology change | read `crates/engine/Cargo.toml:127-139` (`[dev-dependencies]`) and `crates/phase-ai/src/planner/mod.rs:385` | dev-deps are `flate2`, `libc`, `engine` (self), `tempfile`, `insta`, `assert_matches`, `pretty_assertions`, `syn` — **no `phase-ai`**; `quick_state_hash` is `pub fn` in `phase-ai` |
| **(r3)** the existing payload reader must not be reused | read `game_state.rs:21872-21895` | "every caller is a representation destination that widens … ALL SEVEN widen in PHASE 3"; "THE ONLY ADMISSIBLE REPAIR OF THIS FUNCTION IS ITS DELETION"; body is `-> PlayerId { self.controller }` |
| **(r3)** phase 1's goal is the sentence the payload reader excepts | read charter `:1022-1029` | "readable only through an intention-named, **`Option<PlayerId>`-returning** accessor family … Every read site therefore becomes `Option`-shaped here" |
| **(r3)** `:1046` names the `impl StackEntry` surface as phase 1's first path | read charter `:1046-1051` | "`crates/engine/src/types/game_state.rs` — the reader API and the write authority on `impl StackEntry`" |
| **(r3)** `:3051-3053` is the wrong warrant and `:3054-3056` the right one | read charter `:3050-3056` | `:3051-3053` is "the set of narrowings the accessor's return type admits"; `:3054-3056` is "the write authority is the same encapsulation mechanic's other half" |
| **(r3)** step 5 of the in-code protocol refuses both obvious repairs and names the two options | read `planner/mod.rs:3092-3113` | "`.by_default_controller()` makes the replica fold the `Option`"; "`.expect(..)` … mints an after-chained assert-present"; "expose a payload-level reader, or move this replica into `engine`" |
| **(r3)** the protocol's real coordinates | read `planner/mod.rs:3053`, `:3069`, `:3092`, `:3113`, `:3118` | heading at `:3053`; "So, on a red here, in this order:" at `:3069`; step 5 spans `:3092-3113`; `:3118` is the `fn` signature. **Round 2's `:3069-3118` / `:3055-3118` / step-5 `:3092-3114` are all wrong** |
| **(r3)** `BUCKET_A_ROUTED` is the register's paired positive and is spelling-keyed | read census `:682-706` | "V-30's MANDATORY PAIRED POSITIVE … Keyed on the SPELLING and its measured occupancy rather than on a line" |
| **(r3)** the arm's total is bookkeeping, not a tree measurement | read census `:3437-3441` | "FOUR ARE ROUTED and THREE ARE DECLARED … The seven is a bookkeeping total" |
| **(r3)** round 3's three files are already in phase 1's counted span | `git diff --numstat 85a8d7ee5..889a1ffcd -- crates/engine/src/types/game_state.rs crates/phase-ai/src/planner/mod.rs crates/phase-ai/src/tactical_gate.rs` | `313/1`, `363/1`, `87/17` — all present (control: whole span 50 rows) |
| **(r3)** phase 3 already owns the planner's controller fold | read charter `:2436-2437` | "`crates/phase-ai/src/planner/mod.rs` — the direct controller fold and the whole-entry JSON fold, each with the reach-guard comment this phase adds" |
| **(r3)** the census does not mention destructuring patterns | `grep -c -i destructur` over the census module | **0** |
| **(r3)** the census's construction bullet is about needle shape, not pattern position | read census `:320-325`, `:339-341` | "Cause: NEEDLE SHAPE, not reach"; "meaning the field-init POSITION, which is not the same claim as 'no key member sits on a construction LINE'"; "a field-init position holds neither a call spelling nor a dot" — **concurring that punctuation is the wrong key; silent on patterns** |
| **(r3)** Edit C's target bullet makes a boundary claim on an `src`-only sweep | read census `:171`, `:175-177` | "The writer key's four-root boundary, **measured rather than assumed**"; "run over the **`src`** of all thirteen non-walked workspace crates" — no test-tree reach declaration |
| **(r3)** the per-target obligation's coordinate | read charter `:1092-1093` and `:1100-1102` | `:1092-1093` = both passes ran + `1/1` numstat + which instrument produced each half; `:1100-1102` = "Both halves are reported **per target**" |
| **(r3)** phase 2's goal closes at `:2268` | read charter `:2266-2270` | `:2268` is "which instrument covers each.**"; `:2269` blank; `:2270` `### Scope rule` |
| **(r3)** the §2 replacement block reproduces `:2274-2278` | read charter `:2274-2278` | the four-line construction bullet incl. "that file is already a path on this phase's list and the inline modules add none." |
| **(r3)** the `serde_json::to_value` coordinate is `:491`, not `:490` | read `crates/state-codec/tests/integration/full.rs:488-492` | `:490` is `};`; `:491` is `let original = serde_json::to_value(&state).unwrap();` |
| **(r3)** the state-codec construction coordinate is exact | read `full.rs:462-471` | literal opened `:463`, `controller: P0` at `:466` |
| the engine-wasm raw write exists and its receiver is `&mut StackEntry` | read `crates/engine-wasm/src/lib.rs:4318-4323` | `state.stack.front_mut().expect(..)` bound to `entry`, then `entry.controller = PlayerId(0);` |
| engine-wasm also holds constructions, so `:1070-1071` is wrong by omission not wholesale | read `crates/engine-wasm/src/lib.rs:4066-4069`, `:6885-6888`, `:8832-8835` | a shorthand `controller,` and two colon-form fields inside `StackEntry` literals |
| `server-core` **is** constructions-only for this class | enumerate every `.controller` and `controller[,:]` in `crates/server-core/src/` and read each receiver | `filter.rs` sites are `TriggerOrderGroup` / `PendingTrigger`; `session.rs:4557` is a `TypedFilter` builder; the only `StackEntry` site is the construction at `session.rs:9256-9259` |
| the phase-ai test reads exist and are `StackEntry` receivers | read `crates/phase-ai/tests/ai_quality.rs:2951-2958`, `:3093-3099`, `:3324-3330`, `:3424-3430` | each is `.map(\|entry\| entry.controller)` over `runner.state().stack.iter()` |
| the phase-ai / state-codec test constructions exist | read `retarget_fallback_action.rs:91-94`, `:248-251`, `:397-400`; `scenarios.rs:1127-1130`; `ai_quality.rs:1703-1706`; `state-codec/tests/integration/full.rs:463-466` | a `StackEntry` literal naming the field in each |
| a derive-mediated read exists in a newly admitted root | read `crates/state-codec/tests/integration/full.rs:462-491` | `departed_stack_spells` holds the `:463` entry; `:491` is `serde_json::to_value(&state)`. **Context for class 4, not a scope warrant — L4** |
| no phase's scope names those roots | `grep -c -F` over `phase-charter-round-13` | lines containing `state-codec` **0**, `phase-ai/tests` **0**; controls `engine-wasm` **4**, `server-core` **5**, `phase-server` **5** |
| which roots outside engine hold the class at all | token sweep `grep -rl StackEntry --include=*.rs crates/`, minus `engine/src` and `engine/tests`, then read each hit | `lobby-broker/src/protocol.rs:903` and `phase-parser/src/parser/oracle_trigger.rs:17209` are **prose only**; `probe-pin/tests` and `server-core/tests` hold no `.controller` at all. **Reach gap declared in §2.** |
| the reader set's six members and their visibilities | read `game_state.rs:21853`, `:21893`, `:21929`; `game/stack.rs:1459`, `:1501`; `game/derived_views.rs:2852` | `pub` / `pub` / `pub` / `pub` / **`pub(crate)`** / **private** |
| `by_default_controller` points elsewhere for "right now" | read its rustdoc, `game_state.rs:21846-21848` | "For 'who controls this right now', use `game::stack::stack_object_controller`" |
| the reader set is a floor, not closed | read charter `:1111-1121` | "the cardinality is the plan's to measure, and the four names above are a floor, not a closed set" |
| §6's "three-way" is the pre-correction phrasing | `grep -n "four-way\|three-way"` over the charter | `:755` "Correction 1 — the live-controller authority set is four-way, not three-way"; `:1111` "four-way"; `:3046` "three-way" |
| M3's shorthand-vs-pattern ambiguity is live | read `stack_entry_node_reach.rs:507-510`; `loop_period_accessor_answers.rs:34-39`; `engine-wasm/src/lib.rs:4066-4069`; `projection_turn_control_submitter.rs:82-84`, `:185-203` | a bare `controller,` is, respectively: a `StackEntry` shorthand, an `Answers` shorthand, a `StackEntry` shorthand, and a local/parameter |
| the error codes that separate the classes | read charter `:1094-1095` (rename→literal `E0560`), `:2296` (rename→pattern `E0026/E0027`), census `:69-70` (rename→access `E0609`), errata E2a table (privatize→access `E0616`, privatize→literal `E0451`) | reads and assignments share `E0609` at the rename and `E0616` at privatization; the other classes separate by code |
| `StackEntry`'s derive list | read `crates/engine/src/types/game_state.rs:21775-21781` | `#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]`, `pub controller: PlayerId` at `:21779` |
| derive-mediated reads are already the charter's residual | read charter `:1234-1244` and `:1106` | claim 6(e); claim 1 "additionally reports the type's derive list" |
| the derive's read is in generated code in the defining module | read charter `:1235-1237` | "in generated code, inside the defining module, naming no accessor — so no key reaches them and privatization leaves them untouched" |
| four span paths under `crates/engine/tests/`, not two | `git diff --numstat 85a8d7ee5..889a1ffcd -- crates/engine/tests/` | census `4806/0`, `main.rs` `1/0`, `spell_controller_is_derived.rs` `21/21`, `context_ref_slot_hygiene.rs` `1/1` |
| those two files' edits are limb (iii) | added non-header lines containing `Some(` vs. not | **22** / **0** — the control is empty |
| the newly admitted roots are **not** in the landed span | `git diff --numstat 85a8d7ee5..889a1ffcd -- crates/engine-wasm crates/phase-ai/tests crates/state-codec` | **no rows**, exit 0 |
| the write's receiver is publicly reachable | read `crates/engine/src/types/resolved_commands.rs:1377` | `pub entry: Box<StackEntry>` |
| the census's four walked roots are all `src` | read `reader_roots()`, census `:715-732`; `defining_module_file()` `:734-740` | `engine/src`, `phase-ai/src`, `manabrew-compat/src`, `phase-llm/src` |
| the census does **not** walk the admitted test roots | the module's own prose, census `:311-314` | "`crates/engine/tests/` is outside all four walked roots" |
| the census's current attributions, both falsified | census `:269-319` (Edit A) and `:171-187` (Edit B) | "reads AND raw writes → phase 2's privatization"; "phase 2 inherits this coordinate as work it must route" |
| the census already puts the two writes in one class | census `:419-422` | "joins the separate-crate half as an **access** … exactly as `engine-wasm/src/lib.rs:4323` does" |
| receiver-rule recall, and the two sites it misses | census `:88-99`, and the same measurement restated at `:3423-3429` | **1 of 3** on `BUCKET_A_DECLARED`; "misses BOTH `Some(announcement.controller)` sites, because `announcement` is not a whitelisted receiver name" |
| routed write call sites and their kind guards | round-16 matrix Row 2 | **8** routed, **1** guarded, 7 `DEFERRED(phase 4)` |
| no deferral covers the population | `DEFERRED(phase 2)` across five matrices | **0/0/0/0/0**, controls `DEFERRED(phase 3)` 8/1/2/2/3, `DEFERRED(phase 4)` 2/1/1/4/5 |
| phase 1's deferral entries run `:2214-2242`, not `:2212-` | read charter `:2205-2250` | `:2212` is `### Deferrals`, `:2213` is blank, the first entry opens at `:2214`, the last closes at `:2242` |
| the kind-match deferral spans `:2229-2231` | same read | round 1 cited `:2230-2231`; the bullet opens at `:2229` |
| `engine-wasm`'s `cfg(test)` module is type-checked on the host | read `Cargo.toml:5,9`; `.github/workflows/ci.yml:74`, `:833`; `Tiltfile:304` | workspace member, not excluded; `--workspace --all-targets` on host in CI under `-D warnings` and `--all-targets` in Tilt; a separate wasm32 `cargo check`. **A continuously enforced green gate, read from committed config rather than probed.** |
| phase 1's T2 base figure | charter `:3009-3011` | "claim 1's two-pass compiler measurement, which returned **45** production paths at the new base" |
| phase 2's figure already counts `engine-wasm` | charter `:3017-3021`; T2 table cell `:2962` | "with single-file contributions from `engine-wasm`, `server-core`, `manabrew-compat` and `phase-server`"; "the 55 integration-test files … are excluded outright by the rule" |
| the charter's own four-phase T2 table | read charter `:2959-2964` | phase 1 `1 / ≥17 fires / fails (T1)`; phase 2 `1 / ~84 fires / fails (T1)`; phase 3 `3–5 fires / 8 fails / fails (T2)`; phase 4 `4 fires / 8 fails / fails (T2)` — **phases 3 and 4 fire T1 and fail T2**, the mirror of 1 and 2 |
| phase 3's T2 margin | charter `:3001-3005`, `:3028-3035` | 11, "still below the ≥13 threshold"; "Both fail T2 with a five-path margin, not on a tie" |
| `stack_object_controller` is a reader-key needle, dotless because it is a free function | read census `:325-331` | `READER_NEEDLES` carries `stack_object_controller(` with no leading dot |
| the T1/T2 thresholds and the counting rule | read `.claude/skills/engine-implementer/SKILL.md:53-56` | T1 ≥ 2 units; T2 ≥ 13 paths; conjunction only |
| charter mode requires literal scope paths, which is class 6's premise | read `.claude/skills/engine-planner/SKILL.md`, charter output contract | "scope-path hints (literal paths or directories, **no globs** — the orchestrator's frozen `SCOPE_PATHS` representation and T2 directory expansion consume concrete paths)" |

---

## 9. Limits of the instrument — what was NOT measured, deliberately

- **The size of the governed population in any root.** See the preamble. Every
  coordinate in this document is an existence finding; no list is a population and
  no list's length is a figure. The one exception is the **register** in §3.1,
  which is a tracked declaration with its reach stated, not a measurement.
- **Whether any site in the newly admitted roots requires
  `resolving_object_controller` (`pub(crate)`) or
  `announcement_window_controller` (private).** This needs the compiler. §1
  **admits the widening** as an authorized, ΔT2 = 0 contingency rather than
  claiming closure, because claim 2 has already declared the authority set a
  floor.
- **(round 3) Whether `Some(announcement.<payload_reader>())` at register members 2
  and 3 trips any census arm** — the no-totaling arm, the after-chaining rule, or a
  claim-8 reader-key classification. This needs the census compiled and run.
  §3.1a carries it as a **named contingency with both outcomes governed**, and
  §3.1's rule-plus-register repair is correct under either, which is why the
  contingency does not block the revision.
- **(round 3) Whether routing register member 1 through a payload reader leaves
  `replica_quick_state_hash` byte-equal to production.** The *argument* is that it
  folds the identical bytes and that independence is from production's body rather
  than from the type's API, and the differential assertion is its own instrument —
  but the assertion is a test, and running it is the phase plan's, not this
  document's.
- **The privatization error code for a destructuring pattern.** E2a's table covers
  field accesses and struct literals only. §3.1's class 5 says so and names the
  compiler at phase 2 as the instrument; the classification does not depend on the
  code.
- **Whether pass 2's host `--all-targets` in fact type-checks
  `engine-wasm`'s `cfg(test)` module.** §3.2 gives committed-config evidence and
  labels it an inference, strengthened by the observation that `ci.yml:74` is a
  continuously green `-D warnings` workspace gate rather than a statement of
  intent. `:1092-1093` already obliges the phase plan to state which targets its
  error list covered, with the per-target obligation at `:1100-1102`.

**No cargo command was run** for this document and none is owed by it: T1 is an
adjudication against the charter's own unit argument, T2 is a path count under the
counting rule, and every other figure above is a `git` or file read. **The advisory
`WORKLIST.md` cargo-lock row was neither claimed nor needed.** The two measurements
that would need it are the census-arm question above and the
`resolving_object_controller` / `announcement_window_controller` necessity
question; each is carried as a labelled contingency rather than as an asserted
fact, which is what the "write claims in the form that survives the next edit"
discipline asks for. **If the reviewer holds that either must be measured before
this revision governs, the lock is available on request.**

**Tilt is not running and `cargo-nextest` is not installed** — each a
**cannot-answer, never a failure**, and neither is load-bearing for anything above.

**`docs/MagicCompRules.txt` was not grepped.** The only CR tokens in this document
(`CR 901.10b`, `CR 613.1b`, `CR 603.7d-f`, `CR 601.2a`/`CR 601.2i` in quoted code
comments) are carried from the charter, from code rustdoc, and from errata E1
respectively, and none is re-asserted here. Per E1's own warning, that file is
gitignored and differs between worktrees, so a line number in it would not be
portable.

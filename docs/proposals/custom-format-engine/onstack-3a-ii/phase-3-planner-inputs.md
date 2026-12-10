# Phase 3 — planner inputs

Orchestrator-authored, carried forward so phase 3's planner does not re-derive
measured facts or inherit a defect. Companion to `phase-2-planner-inputs`.

**As of `889a1ffcd003decdc4883a8d2759dbda2aa76b18`** (phase 1, round 18 — the
reviewed head), measured in the worktree
`/home/rajah/git/phase/.claude/worktrees/onstack-3a`, which is the governing
lineage for tracked files. Phase 1 is **not yet accepted**; round 20 (the routing
round) was running when this was written, so every coordinate below is an **anchor
to find, not an address to trust** — round 20 edits `game_state.rs`,
`planner/mod.rs` and `tactical_gate.rs`.

**Governing set.** `phase-charter-round-13` → **`phase-charter-revision-1-round-3`**
(frozen; governing where it disagrees **with round-13**) → **`phase-charter-errata`
E1, E2, E2a, E3, E4, E5, **E6, E7`** (the later corrections-and-ratifications
layer, governing on every clause it names). `phase-charter-revision-1` and
`-round-2` are superseded — not authority.

**Two corrections to the sentence that stood here.** It listed only E1-E5 (E6 and
E7 were added 2026-11-10 and are missing), and it put the frozen revision AFTER
the errata, which read literally subordinates the errata to the document the
errata corrects. The revision governs over **round-13**; it does not override the
errata, which post-dates it (mtime 2026-11-10 11:24 vs 2026-11-08 17:12) and
adjudicates specific clauses of it. **E6 carries a user authorization dated
2026-11-10 and cannot be overridden by any artifact in this run.** That
compression cost a round: it propagated into review 28's spawn prompt, produced a
MED finding against correctly-ratified code, and nearly had an executor revert a
user-authorized decision. See `phase-fit` Entry 177.

---

## (a) MED-3 — an OPEN OBLIGATION the frozen revision leaves to phase 3, routed to an option the same document measured unavailable

This is the one item in the charter review that was neither repaired nor closed,
and it is phase 3's to resolve. **Read this before planning phase 3.**

### The obligation

Charter revision 1 §3.1a authorizes phase 1 to add **one `pub` payload-level
reader on `impl StackEntry` returning a bare `PlayerId`**, for the three declared
instruments whose own declared behaviour requires the **payload** because
observing the `Option` destroys them. The revision names it
`controller_for_unwidened_instrument` (phase 1's plan may improve the name).

**In phase 3 the field itself widens to `Option<PlayerId>`**, at which point a
`-> PlayerId` body cannot type-check without a totaling — the same force
`controller_for_unwidened_representation`'s rustdoc records as **"MEASURED:
`E0308`"**. So that member carries a **`DEFERRED(phase 3)`** on its own widening
or deletion, and at that moment the recorded design problem behind
`BUCKET_A_DECLARED[0]` **recurs as a phase-3 question**.

No new deferral entry was added for this, deliberately: phase 3's scope rule
already names both files it would touch — `crates/engine/src/types/game_state.rs`
for the field type, and `crates/phase-ai/src/planner/mod.rs` for *"the direct
controller fold and the whole-entry JSON fold, each with the reach-guard comment
this phase adds"*. **Which fold that entry denotes is phase 3's plan's question
and the revision does not resolve it.**

### The defect: the named answer does not exist

The revision routes the recurrence to **option (b)** — *move the replica into
`engine` beside the type* — *"if the parent charter admits the topology change"*.
But §3.1a **itself measured option (b) unavailable to every phase of this
charter**, and I re-verified that measurement independently rather than inheriting
it:

- `replica_quick_state_hash` (`crates/phase-ai/src/planner/mod.rs:3118`) exists
  **only** to be asserted byte-equal to production's `quick_state_hash`, which is
  `pub fn quick_state_hash` at `crates/phase-ai/src/planner/mod.rs:385`.
- A replica placed in `crates/engine/` **cannot see it**: `crates/engine/Cargo.toml`
  has **no `phase-ai` dependency in any section** — measured, zero matches for
  `phase-ai` in the whole manifest, against a **firing control** of 2 matches for
  `phase-ast` — and `phase-ai` depends on `engine`, so the edge cannot be added
  without a cycle in the normal-dependency graph.
- Reaching `quick_state_hash` from an `engine` target therefore requires either a
  **reverse dev-dependency `engine → phase-ai`** (a workspace-topology change on no
  phase's scope rule) or **relocating production's `quick_state_hash` into
  `engine`** (a production relocation far outside every phase's scope).

So option (b) is a **parent-charter** option, not a phase-1-to-4 one. **Phase 3
inherits an obligation whose named disposition is a measured impossibility.**

### What phase 3 owes, stated as properties — this is NOT my decision to make

MED-3's repair is *"one in-charter fallback named, or an explicit statement that
phase 3 may escalate to the parent charter."* **Phase 3's plan picks; I am
recording the design space and the trap in each branch so no round is spent
rediscovering them.**

1. **Escalate to the parent charter for the topology change.** Honest, and the
   only route that gets option (b). Cost: it is a parent-charter act, not a phase
   act, so it stops the phase. If this is the answer, say so in the plan rather
   than discovering it at implementation.
2. **Widen the reader to `-> Option<PlayerId>` and have the instruments fold the
   `Option`.** *Trap:* this is the one thing the instrument exists to refuse. The
   declared behaviour of site 1 is that the replica folds **the payload and not the
   `Option`** — that is the entire content of the assertion. Widening it does not
   defer the instrument, it **inverts** it. If phase 3 takes this route it must say
   plainly that the instrument is being retired, not preserved.
3. **Total inside the member with a named warrant.** Permitted in principle, but
   the census's **no-totaling arm reds an after-chained assert-present on a
   reader-key member absent a named term-5 warrant**, and the in-code protocol
   refuses the `expect`/`unwrap` spelling for site 1 **by name**. So this route
   needs the warrant written and armed, not asserted.
4. **Delete the replica and re-instrument the property differently.** The
   byte-equality assertion is a means, not the end; the end is that production's
   fold and the replica's fold agree. A different instrument for the same property
   may be cheaper than preserving this one across the widening. Unexamined — worth
   examining before (1).

**Whichever is chosen: the member's rustdoc already carries the
`DEFERRED(phase 3)`** (the form `controller_for_unwidened_representation` uses),
so phase 3's plan must enumerate it as inherited **work**, not discover it as a
surprise.

---

## (b) Two bare-`PlayerId` readers will exist, they are NOT interchangeable, and conflating them obstructs a deletion phase 3 is chartered to perform

After phase 1, `impl StackEntry` carries **two** `pub` readers returning a bare
`PlayerId`. They look alike and are not:

| member | caller class | phase-3 disposition |
|---|---|---|
| `controller_for_unwidened_representation` (`game_state.rs:21893` at this base) | **representation destinations** that do not yet represent absence | **ALL SEVEN callers widen in phase 3**, and its rustdoc states *"THE ONLY ADMISSIBLE REPAIR OF THIS FUNCTION IS ITS DELETION"*, once the last destination has widened |
| the new instrument reader (§3.1a) | **instruments** whose declared behaviour requires the payload because observing the `Option` destroys it | **§(a) above — unresolved** |

Three consequences for phase 3:

1. **Its rustdoc obliges you:** *"A later phase's plan must enumerate this
   function's call sites and account for each."* That enumeration is phase 3 plan
   work, not implementation work. Note the rustdoc asserts **seven** — treat that
   as a figure to re-measure, not to quote; it is an unarmed cardinality in a
   tracked file, which is exactly the defect class this run has repeatedly paid
   for.
2. **None of the three instrument sites is a representation destination, and none
   widens in phase 3.** An eighth caller of the *representation* shape
   **falsifies that rustdoc and obstructs the deletion**. The two rustdocs
   cross-reference precisely so neither reads as the other's overflow — preserve
   that.
3. **The deletion and §(a) are different problems with different answers.**
   Resolving one does not resolve the other, and a plan that treats "the bare
   `PlayerId` readers" as one population will get both wrong.

---

## (c) Carried declared items, not yet closed anywhere

Pointers only; each is recorded in full in the round's declared-items files.

- The **prose-keyed unprotected site** in `crates/engine/src/game/derived_views.rs`
  (~`:2804` at this base).
- **`expression_end`'s literal-blindness.** Both directions are declared in the
  census: **over**-reach fails **CLOSED**, **under**-reach fails **OPEN** (a
  `,`/`;` at depth 0, or an unbalanced bracket, inside a string literal on a
  continuation line yields a *spurious* boundary, and a truncated window is then
  reported COMPLETE). Reachability is low and argued in the census rather than
  asserted. **Literal-awareness in the scanner is a real improvement and was
  deliberately declined as out-of-round three times** — if phase 3 wants it, it is
  a named piece of work, not a drive-by.
- The **five pre-existing out-of-span `CR 603.7a-c` / `a-b` citations**. Out of
  every phase's span so far; nobody owns them yet.

---

## (d) Standing constraints phase 3 inherits

- **`docs/MagicCompRules.txt` is gitignored and NOT shared between worktrees** —
  main's copy and this worktree's differ (2026-09-06 vs 2026-09-28, uniform **+2**
  offset through 603.7). **Two agents can "verify" the same CR number against
  different rules text.** Always carry the **rule number plus the quoted
  sentence**, never a line coordinate, and say which copy you grepped.
- **Charter revision requires surfacing to the user.** Charter revision 1's own
  review loop consumed **3 of 4** cycles (blocking series 2 → 2 → 0) and **1 is
  held in reserve**; the original charter's loop consumed all 4 of its own. A
  further revision opens a further loop. Reading these as one global allowance is
  wrong.
- **`client/public/card-data.json` is gitignored, not shared between worktrees,
  and has THREE states:** absent → two tests print a skip notice and report `ok`
  (**a vacuous pass — zero failures is news, not green**); **stale** → a loud,
  *unrelated* deserialization failure (this worktree's copy is stale at this
  base); current → real signal.
- **Tilt is NOT running and must not be installed; `cargo-nextest` is NOT
  installed.** Each is a **cannot-answer, never a failure**.
- **`grep` here is `ugrep` 7.8.4**, which silently reads nothing and **exits 1**
  with no stderr when its stdout is the file it is reading. Write summaries to a
  **sibling** file. **If an exit status contradicts the narrative beside it, the
  exit status is the finding.**
- **Use absolute paths for every file you measure.** `cd <dir> && <cmd>` is not
  reliable across tool calls here, and the same relative path names different
  files in different worktrees — one of them silently read the main checkout's copy
  of a file that differs from this worktree's by 10,000+ lines.
- **Cargo discipline, per invocation, never around an enclosing script:**
  `CARGO_TARGET_DIR=/home/rajah/.cache/cargo-target-onstack-3a CARGO_INCREMENTAL=0 flock /tmp/claude-1000/cargo.lock nice -n 19 cargo …`
  plus the advisory `WORKLIST.md` cargo-lock row, which belongs to the
  **orchestrator** because claiming it is a commit. Never `cargo clean`, never
  `cargo-sweep`, never prune that target dir.
- **New engine tests go in `crates/engine/tests/integration/`** with a `mod` line
  in `tests/integration/main.rs` — never a new top-level file under
  `crates/engine/tests/` (guarded by `no_top_level_test_binaries`).

---

## (e) THE OPTION-WIDENING FAIL-OPEN POPULATION — phase 3's largest inherited hazard, and it is BROADER than the phase-1 record first stated

**Added after review 21 (phase 1), which falsified the narrow statement of this
item. Read this before planning phase 3's widening.**

Phase 1 routed ~96 reads through `by_default_controller() -> Option<PlayerId>`.
Today the accessor is **total** (`Some(self.controller)`), so every routed
assertion is `Some(_)`-vs-`Some(_)` and the whole population is inert. **Phase 3
widens the field to `Option<PlayerId>`, and at that moment every one of these
becomes a potential vacuous pass.**

### The hazard has (at least) TWO shapes, not one

The phase-1 declared item keyed this inheritance to *"any assertion that can
become `None == None`"*. **That statement is too narrow and review 21 found a
counterexample in the span:**

| shape | spelling | how it fails open at phase 3 |
|---|---|---|
| **equality** | `assert_eq!(a.by_default_controller(), b.by_default_controller())` | both sides `None` → `None == None` passes, asserting nothing |
| **exclusion** | `.all(\|s\| !s.controllers.contains(&Some(P1)))` | an absent controller contributes `None`; `contains(&Some(P1))` cannot see it → passes, asserting nothing |

The exclusion shape is **structurally the charter's term-1b hazard**, which
`is_controlled_by_other_seat`'s own rustdoc calls *"the single most consequential
wrong spelling in the vocabulary."* The witness is
`crates/engine/tests/integration/trigger_batch_after_sba.rs:1685` (resolve by
content), inside `elimination_keeps_the_survivors_batch_whole`, whose first
assertion is `assert!(eliminated(&r, P1))` — **so the test's own subject is what
produces the absence that defeats it.** Phase 1 round 21 closed that one site with
a paired positive.

**Do not assume those are the only two shapes.** Any predicate whose truth depends
on an `Option` being `Some` can fail open once `None` is representable:
`is_some_and`, `filter(..).count() == 0`, `position(..).is_none()`,
`matches!(x, Some(p) if ..)`, a `HashSet<Option<PlayerId>>` membership test, a
`!=` against `Some(..)`. **Phase 3's plan owes an enumeration of the population by
SHAPE, derived from the definition of the hazard rather than from the two
instances already known** — the run has paid six times for expectations derived
from one observed instance.

### Why only one site carries a guard today

Of the routed population, exactly one presence guard was added:
`crates/engine/tests/integration/cr733_resolved_stack_push.rs:148` (an
`is_some()`). Everything else relies on the accessor's totality, which is **exactly
the property phase 3 removes.** So phase 3 does not inherit a few awkward sites —
it inherits the entire routed population, minus one.

### The instrument that already exists, and its reach limit

The census arm `no_reader_line_totals_the_option_into_a_seat` polices totaling
(`expect`/`unwrap`) on reader-key members, and the `absence=TRUE` tag class
requires a derivation. **Neither detects a fail-open exclusion**, and the census's
reader key does not walk test roots, so no tag was owed at the
`trigger_batch_after_sba.rs` site — which is why it reached review rather than an
arm. **If phase 3 wants this class gated rather than audited by hand, the gate has
to be built; it does not exist today.** Treat that as named phase-3 work, not a
drive-by.

### The one thing that makes this tractable

`E0308` at every use site. Once the field is `Option<PlayerId>`, the compiler
enumerates the population for you — the same mechanism that made phase 1's
rename probe worth more than every text instrument tried against it (a regex
floored at 12 and a text sweep returned 57 where the compiler found 96 across 48
files). **Phase 3's enumeration instrument is a build, not a grep.** Budget for
that and do not accept a text-derived cardinality.

### The exclusion-shape population is MEASURED for the direct form and a LOWER BOUND for the derived form

Added after phase 1 round 21, whose executor named this as its own largest
evidence gap. **Measured by the orchestrator at round 21's candidate
`5bcebb81b`:**

| population | measurement | instrument |
|---|---|---|
| **direct** — an exclusion shape on the same line as `by_default_controller()` | **0** | `grep` over `crates/engine/tests/`, `crates/phase-ai/`, `crates/engine/src/` for `assert_ne!`, `!matches!`, `is_none()`, `!= Some`, `count() == 0`, `.position(`, `!…contains`, **against a FIRING CONTROL of 49** for the equality shape `== Some(` through the same pipe and scope |
| **derived** — `by_default_controller()` `.map()`ed into a collection that is tested **elsewhere** | **21 sites** (6 of them in `crates/phase-ai/`) | same scope; **this is a LOWER BOUND, not a population** |

**Why the derived figure is only a lower bound, and why no better grep fixes it.**
Round 21's F3 site was exactly this shape: `s.controllers` was built by
`.map(|entry| entry.by_default_controller())` in one function and tested with
`.contains(&Some(P1))` in another. **Grep cannot follow a value past its
binding**, so the 21 `.map` sites are the *producers*; each one's consumers may
or may not be exclusion-shaped, and nothing text-based links them. The executor
drew the right conclusion against itself: *"What would close it is not a better
grep."*

**The instrument that settles it is the one phase 3 performs anyway.** Widen the
field to `Option<PlayerId>` and `E0308` enumerates every site whose `Option`
comparison changes shape — producers and consumers alike — exactly as phase 1's
rename probe enumerated 96 reads across 48 files where a regex floored at 12 and
a text sweep returned 57. **Budget for that enumeration as phase 3's first act
and do not accept a text-derived cardinality for this population.** Treat the 21
as a seed list for checking the compiler's answer against, never as the answer.

**One already closed, so do not re-close it:** `trigger_batch_after_sba.rs`'s
site (resolve by the message string *"paired positive: no priority snapshot"*,
which occurs exactly once in `crates/`) carries a reach guard plus a paired
positive that **cannot pass when a controller is absent**, witnessed failing at
exit 101 under absence injected at `drive()`'s `Snapshot.controllers`. Its
sibling consumer in the same file (`enters_with_counter_choice_joins_the_dies_batch`)
compares against explicit `Some(..)` literals and so is already fail-CLOSED.

---

## (f) A SWEEP KEYED ON ADDED TEXT ANSWERS "DID THE PHASE WRITE A FALSE CLAIM" AND NEVER "DID THE PHASE MAKE AN EXISTING CLAIM FALSE" — and only the second question scales with a refactor

Added after phase 1 round 22, whose executor named this as its own largest
evidence gap. **It is the right shape of question for phase 3 and the wrong shape
for a grep.**

### The asymmetry

Rounds 21 and 22 swept the phase's prose for unasserted cardinalities. Both keyed
the **population** on *added text*: a sentence was in-population only if one of
its own lines was added in the span. That instrument can only find a claim **the
phase wrote**. It is structurally blind to the converse:

> **a comment whose text is entirely pre-existing, but whose truth the phase's
> additions falsified.**

Round 22's own finding was the first kind — a claim that went stale because a
caller **was added to it**. A pre-phase comment reading *"every caller of X …"*
that a later phase quietly makes false carries **no added line at all**, so a
sweep keyed on additions never sees it.

### The size of the unexamined population, in units

Measured by round 22 over the span's `crates/**/src/**` files:

| quantity | figure |
|---|---|
| files in span under `crates/**/src/**` | **47** |
| comment runs in those files at the candidate | **27,295** |
| runs touching an addition (i.e. the swept population) | **181** |
| **runs of pre-existing prose in those same files, never swept against the phase's additions** | **~27,114** |

The phase added roughly 2,200 lines to those 47 files. **"It survived because no
sweep had ever been run" is the sentence round 21 wrote about the census and round
22 wrote about `src/`. It is now true of a population two orders of magnitude
larger**, and it is pointing at phase 3 rather than at phase 1.

### Why the instrument is NOT a better sweep

Do not budget a text sweep for 27,000 comment runs. **Phase 3's widening is the
instrument that answers this question by construction:** when
`StackEntry.controller` becomes `Option<PlayerId>`, every stale claim about
controller reads in those files is forced to a **compile error** at the site it
describes — the same reason phase 1's rename probe found 96 reads where a regex
floored at 12 and a text sweep returned 57.

**So phase 3 should expect, and plan time for, prose repair at the sites its
`E0308` cascade lands on.** Each one is a comment whose premise the widening just
changed, and the cascade hands you the list for free. The cheap mistake is to fix
the type error and leave the sentence above it describing the old world — which is
precisely the defect class phases 1's rounds 21 and 22 spent two rounds repairing,
reintroduced wholesale by the phase that had the enumeration in hand.

### One concrete carried item

**`crates/engine/src/game/elimination.rs` cites an in-code line coordinate**
(`:278` at round 22's candidate, true then). It is the **only raw coordinate in the
phase's `src/` additions** and is **silently falsifiable** — an insertion above it
breaks it with no textual hint, and no test asserts it. The cheapest repair is a
one-line restatement by content. Out of phase 1's scope by the round's bounding
rule; cheap for whichever phase next edits that file.

### A second, smaller carried item

`replace_controller`'s rustdoc (in `crates/engine/src/types/game_state.rs`) makes
a **kind-guard exclusivity** claim across its call sites. Round 22 measured the
figures as TRUE and corroborated the exclusivity limb for **3 of 7** call sites,
leaving **4 unmeasured** — explicitly a **cannot-answer, not a pass**. All 8 call
sites are enumerated in `phase-1-round-22-matrix`.

==========================================================================
§(g) — ADDED AT PHASE 1 ROUND 23. Two items: a stale transcription you will
meet, and the measured PRICE of the E5 fragment amendment.
==========================================================================

**(1) A stale transcription in a third tracked file, measured and NOT repaired.**

`crates/engine/tests/integration/spell_controller_is_derived.rs` transcribes:

  *"mutate's target recheck
  (`FilterContext::from_source_with_controller(entry.id, entry.controller)`)"*

The real call, in `crates/engine/src/game/stack.rs`, now reads
`entry.by_default_controller().expect("CR 112.2 + CR 113.8 + CR 603.7d-f: …")`.
**The field read is gone — phase 1's span routed it.** Control
`from_source_with_controllerZZ` -> 0. Declined at round 23 as outside that
round's frozen scope (a third file would have widened the gate's recompile), and
recorded in `phase-fit` Entry 162 §(b) with its measurement. Resolve it by
content; do not trust the coordinate.

**The rustdoc's substantive REVERT-FAILING claim is still TRUE**, so this is a
stale **spelling**, strictly weaker than the census defect that produced it.

**(2) THE E5 FRAGMENT AMENDMENT IS NOT A ONE-LINE EDIT, and here is the number.**

Errata **E5** currently covers a transcribed `file:line`. Widening it to cover any
transcribed **fragment** (spelling, identifier, quoted call) has been parked for
the user across three rounds, and round 23 produced the first measurement of what
it would cost.

In that ONE file: **17 references to the spelling `entry.controller`** — 12 in
comments, 5 in assert messages (control -> 0) — **and only the transcription is
falsified.** The other 16 name the **CONCEPT**, e.g. *"answers `entry.controller`
per CR 113.8"*, *"`entry.controller` (the by-default caster)"*, and they **remain
TRUE**, because `by_default_controller()` **is** the by-default reader.

**So the amendment needs a rule separating a TRANSCRIPTION from a CONCEPT NAME,
or it generates ~16 false positives in a single file.** A sweep that flags all 17
is not a stricter instrument; it is an instrument with a 94% false-positive rate,
and it would bury the one real finding. **That discriminator is the open design
question**, and it is the same missing piece that bounds the whole-span fragment
sweep below.

**(3) WHOLE-SPAN SIZING of the fragment limb, so phase 3 knows what it inherits.**

Round 23's executor ran the fragment sweep over **one** file and then sized the
rest honestly. Over all **98** `.rs` files the span touched: **30,727 joined
comment runs**; **36 distinct `file:line` anchors** (35 never resolved by anyone;
the 36th, `derived_views.rs:2804`, resolves and byte-matches its quotation —
the limb's negative case, which is what makes the method credible); **3,020
distinct code fragments**; corpus 3,266 files / 157.7 MB; controls fire. **109
resolve nowhere.**

**That 109 is a REACH, not a population**, and two instrument limits bound it —
both must be fixed before any figure is quoted from it:

  (i) the run-join inserts one space per line break, so a **wrapped**
      transcription cannot resolve literally (visible as fragments with internal
      space runs);
  (ii) most of the 109 are **schematic AST notation**, and the
      transcription-vs-concept discriminator of (2) is the missing piece.

Enumeration parked at
`/tmp/claude-1000/-home-rajah-git-phase/f20f947f-6cc0-4f64-b6f9-3df2b59038d8/scratchpad/gapsize23b.out`
(scratchpad — session-scoped, treat as expiring; re-derive rather than cite).

**The honest closer is still phase 3's widening, not a bigger grep** — see §(f).
Every stale controller claim is forced to a compile error at the site it
describes. **The cheap mistake, restated because it is the one you will actually
make:** fix the type error and leave the sentence above it describing the old
world. Round 23 is the existence proof that this happens — the span routed two
writes and left two bullets describing them for three rounds.

==========================================================================
§(h) — ADDED AT PHASE 1 ROUND 26. A BEHAVIOURAL CHOICE phase 1 could not
make, at a site where phase 3's compile-error backstop PROVABLY DOES NOT FIRE.
==========================================================================

**The site.** `crates/engine/src/game/ability_utils.rs`,
`pub(crate) fn last_known_permanent_controller`. Find it by function name; this
entry deliberately carries no line numbers.

**The shape, measured at phase 1's round-25 candidate `72d99f9a5` against
`PHASE_BASE_SHA 85a8d7ee5`:**

```
BASE:      pub fn stack_object_controller(…) -> PlayerId            // NOT Option
           return Some(stack_object_controller(state, entry));      // can never be None
CANDIDATE: pub fn stack_object_controller(…) -> Option<PlayerId>
           return stack_object_controller(state, entry);            // CAN be None
```

The rung sits inside `if let Some(entry) = state.stack.iter().find(…)`, and the
`lki_cache`/live-row fallback sits **after** that `if let`. So from this
candidate onward, a `None` arriving from the stack rung **returns out of the
function without consulting the `lki_cache` or the live row.**

**It cannot happen today.** `by_default_controller` is `Some(self.controller)`,
unconditional, so `stack_object_controller` never returns `None` and the site is
verdict-identical. Phase 1 changed no behaviour here. **The hazard is latent and
it arms the moment phase 3 widens the field.**

**THE DECISION PHASE 3 OWES, stated as a question and NOT as my answer.** When a
stack entry has no by-default controller, should
`last_known_permanent_controller`:

- **(i) short-circuit** — return `None`, i.e. "the object is on the stack and the
  stack has no controller for it", which is what the code does today; or
- **(ii) fall through** — consult `lki_cache` and then the live row, on the
  ground that an object both on the stack AND present in `lki_cache` has a
  recorded last-known controller that is a better answer than `None`?

Under (i), from phase 3 onward such an object yields `None` **where the LKI cache
holds the right answer** — a *wrong* answer for "its controller" effects, not a
conservative one. Under (ii), the function stops being a pure delegation and its
`CLOSURE: delegated(stack_object_controller)` disposition must be re-derived.
**This is a CR 608.2h question about last-known information, not a plumbing
question** — decide it against the rule, and annotate whatever you choose.

**WHY THIS ENTRY EXISTS AT ALL, AND WHY IT IS NOT JUST ANOTHER CARRIED ITEM.**
§(f) says phase 3's widening is the honest closer for stale controller claims
because it *"forces every stale controller claim to a compile error at the site
it describes."* **This site is a measured counterexample.** At the candidate,
`last_known_permanent_controller` and `stack_object_controller` are **both
already** `Option<PlayerId>`, so widening the field changes
`stack_object_controller`'s body but **not its signature**, and
`last_known_permanent_controller`'s body keeps compiling byte-for-byte. **Phase 3
will get no type error here.** The claim above it will simply become false in
silence.

So: **§(f)'s backstop is real but it is not total, and this is the first measured
hole in it.** Treat §(f) as covering the sites where a signature changes, and
treat *delegation wrappers that are already `Option`-typed on both sides* as a
population the backstop cannot see. **Phase 3 should enumerate that population
rather than assume the compiler will surface it.** A starting key: functions
returning `Option<PlayerId>` whose body `return`s another `Option<PlayerId>`
controller authority directly.

**Provenance.** Found by review 26 as a MED, upheld on independent re-measurement
(run record, Entry 170). Repaired in phase 1 **comment-only** — the sentence was
replaced with a statement of what the delegation leaves behind, modelled on
`game/layers.rs`'s `WHAT SKIP LEAVES BEHIND` sibling (the sole occurrence of that
phrase in `crates`), which handles the identical shape correctly and defers its
own behavioural choice to phase 3 by name. **The behaviour was deliberately left
untouched, because changing it in phase 1 would have broken the
no-behaviour-change charter.**

**Measured when this entry was written:** `last_known_permanent_controller`
appeared **0** times in `phase-2/3/4-planner-inputs`,
`phase-charter-revision-1-round-3` and `phase-charter-errata`, against a control
(`by_default_controller` in this file) at **8**. Nothing carried it. **That is
why it is written down here now** — the phase-1 repair fixes the sentence, and
only this entry carries the decision.

================================================================================
## §(zz) CARRIED FROM PHASE 2's EXECUTION — four facts that cost phase 2 real
##        rounds. Read this before designing any compiler-based instrument.
================================================================================

Added by the orchestrator while phase 2 was executing, from adjudications in
`phase-fit` entries 205–217. These are measured facts and measured lessons, not
advice. Each names where to re-verify it, because every one of them is the kind
of claim this run has seen go stale.

### (zz.1) `phase-engine` HAS A SELF DEV-DEPENDENCY, and it breaks error-level
###        instruments on the lib. **This will bite phase 3.**

    crates/engine/Cargo.toml:134, under [dev-dependencies] at :127
      engine = { path = ".", package = "phase-engine", features = ["test-support"] }

`crates/engine/src` carries ~1200 uses of `engine::`, so the lib's own test code
links the extern crate. Consequence, measured during phase 2's execution: **the
`lib test` unit is a CONSUMER of the lib's rmeta, so a failed lib SKIPS it.**

Phase 2 planned an error-producing instrument (rename the field, read `E0560`)
and required 31 class-A coordinates from the `lib test` unit. On the frozen base
that invocation printed 16 errors from the lib and **nothing from the lib-test
unit** — 0 of 31. The substitute was a **warn-only** `#[deprecated]` marker,
which keeps the lib green so the unit is scheduled.

**The general rule: an error-level instrument on `phase-engine`'s lib cannot
report anything from any unit that links the lib.** If phase 3's `E0308` green
tree is meant to enumerate a population inside `cfg(test)` code in that package,
it has this problem. A warn-only instrument does not.
Differential control that establishes it (reproduce before relying on it): an
isolated two-file crate WITH a self dev-dep does not schedule the lib-test unit;
the same crate WITHOUT one emits its own `cfg(test)` errors while the lib fails.

### (zz.2) `test-support` IS NOT A DEFAULT FEATURE, so figures differ by invocation

`[features]` in that manifest has **no `default` key**. `test-support`'s only
activators are two bins' `required-features` and the self dev-dep above. So
`#[cfg(feature = "test-support")]` bodies — including
`controller_for_unwidened_instrument` (gate at `game_state.rs:22023`) — are
**compiled under `--all-targets` and NOT under `--lib`**. Phase 2 required 4
`E0609` on a `--lib` leg where the right figure is 3, and that defect was
committed *inside the repair* of a different defect in the same leg.
Also not default and not activated anywhere in the workspace: `cli`, `forge`,
`proptest`. They suppress **52 + 24 + 2** declared tests in `crates/engine`
alone, and `#[ignore]` suppresses **17** more — none of which phase 2's plan
mentioned until its eighth round.
**Rule: a test or site count is meaningless without the invocation that selects
it. State the invocation beside every such figure.**

### (zz.3) WRITE DERIVATION RULES, NOT FIGURES

Phase 2's plan produced a better-but-still-wrong figure **twice** (a false
cross-unit-duplication mechanism; a figure carried across a changed invocation),
and a third was already queued when the form was changed instead. After the
change, three figures the orchestrator fed the planner turned out wrong or
ambiguous and **none became a criterion**, because the instruction was to write
the rule.
**A figure in a plan is a liability proportional to how many rounds it must
survive; a derivation rule is not.** Prefer: name the key and have the executor
derive the number; state expectations as *(declared − named gate set)*; make
deviations **record-and-proceed**, with only the reading that condemns the
instrument stopping the run; and express a gate set as a **deduplicated union of
coordinate sets, never a sum of counts** (summing double-subtracts any member of
two sets).

### (zz.4) LABEL A BORROWED MEASUREMENT AT EVERY POINT OF USE

Phase 2's plan took one measurement from a reviewer rather than making it
itself, flagged it four times as borrowed, and attached a fallback. **It is the
measurement that broke** — and for a precise reason: the reviewer's isolated
probe had no self dev-dependency, so it measured the general case correctly and
this package's case wrongly. A plan that had quietly adopted it would have had
no reason to doubt it.
**The borrowed measurement is disproportionately likely to be the one whose
scope does not match yours, because an isolated probe is isolated from your
manifest too.** Label it where it is used, not only where it is acquired.

### (zz.5) THE EXECUTABLE LAYER IS A SEPARATE REVIEW AXIS

Phase 2's plan passed **five** full reviews, the fifth returning no blockers and
no material gaps. Two targeted reviews that read only the **executable** content
— spellings, commands, required-result figures, order, coordinates — then
returned **17 findings including three HIGH**, one of them in the plan's first
executable block (a call spelled `Self::new` at 31 sites where `Self` does not
exist, so `E0411` ×31).
**A review loop converging on one layer is evidence nobody read the others, not
that they are clean.** When a loop converges, the question is not "is it clean?"
but **"which layer has every round been reading?"** For a plan in this pipeline
the executable surface is the step list and the verification matrix; budget one
scoped pass for each, and treat instrument reach and design as out of scope for
those passes so they actually get read.


# Phase 4 planner inputs — `onstack-3a-ii`

Orchestrator-authored, append-only. Measured carry-forward for **phase 4**:
*move the exhaustive `StackEntryKind` match inside the write authority.*

Everything below was measured at phase 1's round-24 candidate
`0ae69683c9ace4fabdbed3a5afbe6cd82d116fd3` in the governing worktree
`/home/rajah/git/phase/.claude/worktrees/onstack-3a`, with its control stated.
**No line numbers are recorded on purpose** — phase 1 round 24 added 21 rustdoc
lines inside `types/game_state.rs` and shifted every coordinate in that file
(the write authority's own definition moved, and both inline test writes moved
with it). Anchor by file plus enclosing function; regenerate with the command
the authority's rustdoc now names.

---

## §(a) The write-authority call-site population, measured and partitioned

`git grep -n 'replace_controller(' -- crates` returns **18 matching lines** at
this candidate (control `replace_controllerZZ(` → **0**). The partition is
exact, and a phase-4 planner should reproduce it rather than trust it:

```
10  real call sites
 1  the authority's own definition      (pub fn replace_controller, game_state.rs)
 1  the rustdoc's own mention of the regenerating grep command
 6  census mentions                     (stack_entry_controller_classification_census.rs)
--
18
```

The ten real call sites, by file (two files hold two each):

```
crates/engine-wasm/src/lib.rs
crates/engine/src/analysis/resource.rs                      x2  (fixture shapers)
crates/engine/src/game/effects/epic_tests.rs                    (push-order shaper)
crates/engine/src/game/planechase.rs                            (THE guarded one)
crates/engine/src/types/game_state.rs                       x2  (inline #[cfg(test)])
crates/engine/tests/integration/cr733_resolved_stack_push.rs
crates/phase-ai/src/planner/mod.rs                              (board shaper)
crates/phase-ai/src/tactical_gate.rs                            (board shaper)
```

**Exactly one carries a real call-site kind guard:** `game/planechase.rs`'s
phenomenon handoff, guarded on `StackEntryKind::TriggeredAbility` per CR 901.10b.
The other nine carry none. **That is what makes phase 4's move-inside a real
behavioural consolidation rather than a restatement** — and one of the nine says
so in those words at the site.

## §(b) Nine of the ten sites self-declare their guard status. ONE IS SILENT.

Measured per site over the preceding ten lines, **joined and
whitespace-normalized** before matching, with the classification term
`kind-warranted-write` stripped (it appears on every write tag and is the
census's warrant vocabulary, not a statement about the call site):

```
DECLARES  9   (planechase included — it declares its CR 901.10b guard)
SILENT    1   crates/engine/src/types/game_state.rs,
              fn the_by_default_reader_is_snapshotted_and_not_the_live_reader
              tag reads: "CTRL write kind-warranted-write | absence=n/a |
                          the only revision path"   <- no guard statement
```

Key validated against both a known declarer and the known silent member;
negative control (`zzkind guardzz` over the same joined contexts) empty.

**Phase 4 should expect to add the guard statement at that one site**, so the
authority's own population is uniformly self-describing before the match moves
inside it. Everything else is already annotated.

### The instrument warning attached to this figure, because it bit twice

This number was wrong twice before it was right, both times from a
**line-oriented key against a phrase that wraps across a line break**:

- The orchestrator's fix-24 brief asserted the population *"is already
  self-declaring and grep-discoverable"* — a universal, false at the silent site.
  **A conclusion verified over a named subset is not a universal over its
  population.**
- A corrected per-site sweep then reported **7 of 9** declaring, because
  `effects/epic_tests.rs` states *"NO call-site kind / guard, like
  `analysis::resource`'s fixture shaper"* **split across two lines**, which no
  line-oriented grep can match. Joining the comment run first gives **8 of 9**.

So: **join the comment run before matching any phrase in this codebase's
annotations.** The run-join inserts one space per line break. A fixed-string zero
on a multi-token phrase here is an instrument artifact until a **sub-pattern**
control (the bare symbol, one token) proves the phrase is genuinely absent. A
`…ZZ`-style whole-pattern control returns 0 in both cases and therefore
discriminates nothing.

## §(c) What phase 1 left in the authority's rustdoc, and why it is shaped that way

Phase 1 round 24 (finding F1, MED) rewrote `replace_controller`'s rustdoc. It had
enumerated the non-authority call sites as a roster and **the roster omitted two
of the ten** (`engine-wasm/src/lib.rs` and `cr733_resolved_stack_push.rs`) while
presenting itself as exhaustive.

The repair deliberately **replaced the roster with the regenerating `git grep`
command plus the rule**, so the text carries no cardinality and no member list to
go stale. Phase 4 will move the match inside this function and will be editing
exactly this rustdoc. **Do not reintroduce a roster.** State the rule, name the
command, and let the compiler and the census carry the population.

Note for the record: the omitted sites were **not** misleading in substance —
each self-declares verbatim at its own site (*"Routed through the single write
authority. … is NOT a CR 901.10b planar handoff, so it carries no call-site kind
guard — the authority's own DEFERRED(phase 4) population."*). The universal was
true at all ten; the enumeration presented as exhaustive was the defect. That is
a coherence finding, not a correctness one, and review 24's rationale for it
(that a phase-4 planner would be actively misled about the guard population) was
**wrong in the direction that matters** — the sites tell you the truth if you
read them.

## §(d) Standing constraints phase 4 inherits

- **`CTRL ` tag arithmetic is 150 OCCURRENCES** over the four walked
  `reader_roots()` (`crates/engine/src`, `crates/phase-ai/src`,
  `crates/manabrew-compat/src`, `crates/phase-llm/src`) — 142 reads + 8 writes.
  Control `CTRLZZ ` → 0. Phase 4 will change the write side legitimately;
  **state the intended delta in writing before measuring**, because an
  unintended move is otherwise indistinguishable from an intended one.
- **The phase spans four packages.** `cargo test -p phase-engine` verifies
  **one** of them. Two of the ten write sites live outside `phase-engine`
  (`engine-wasm`, `phase-ai`), so a phase-engine-only gate cannot see them.
- **`cargo test` fail-fasts ACROSS test binaries**; the engine integration suite
  is sharded into 5 binaries and the package runs 13. Use `--no-fail-fast`.
- **The stale gitignored `client/public/card-data.json`** produces exactly two
  unrelated failures in a full-package run and **zero** in a `--test integration`
  run. The expected count is scope-dependent; a third failure is real.
- **`grep` here is `ugrep` 7.8.4**: it silently reads nothing and exits 1 when
  its stdout is the file it is reading, and `grep -v '^+++'` is **invalid regex**
  (it errors out to 0 on every leg, including the control).
- **CR annotations** must be grep-verified against `docs/MagicCompRules.txt`,
  which is **gitignored and differs per checkout** — carry the rule number plus
  the quoted sentence, never a line number, and say which copy was grepped.
  CR 901.10b is the planechase handoff's rule and is the only CR the guard
  population depends on.

---

## §(z) GOVERNING CHARTER PRECEDENCE — appended after review 30, and it is
##      the one section in this file you must not take second-hand

Review 30 found that this file lacked a complete precedence statement. That is
the exact shape of the most expensive failure in this run, so it is closed here.

**The rule, in full, with its qualifier:**

```
phase-charter-round-13
  -> phase-charter-revision-1-round-3   (FROZEN; governs on direct
                                         disagreement WITH ROUND-13)
  -> phase-charter-errata  E1 E2 E2a E3 E4 E5 E6 E7
                                        (the LATER corrections-and-
                                         ratifications layer — mtime
                                         2026-11-10 11:24 against the
                                         revision's 2026-11-08 17:12 —
                                         governing on every clause it names)
```

`phase-charter-revision-1` and `phase-charter-revision-1-round-2` are
**SUPERSEDED and are NOT authority.**

**The qualifier is load-bearing in BOTH directions.** The revision governs on
direct disagreement with round-13, AND the errata govern on every clause they
name. E6 and E7 do not disturb the revision's authority — E6 ratifies a §3.1a
obligation's MEANS rather than overriding its text, and E7 is a process rule
binding no charter section.

**DO NOT USE A "LAST WINS" ARROW.** An arrow reading
`round-13 -> errata -> revision (frozen)` is, read literally, an inversion: it
subordinates the errata to the document E3 and E6 explicitly correct. That
rendering is adjudicated in `phase-fit` **Entry 177 §B**, which calls its arrow
order "loose shorthand". Cite Entry 177 §B **by name**, never a line coordinate
into a 1.4 MB append-only file.

Two pieces of internal evidence settle the ordering independently of anyone's
rendering, so you never have to trust mine: **E3 declares itself "authoritative
over `phase-charter-revision-1-round-3`'s §3.1a framing"**, and **E6 quotes and
adjudicates that same revision's Authorized-exception blockquote.** A document
that adjudicates another cannot be subordinate to it.

**E6 CARRIES A USER AUTHORIZATION dated 2026-11-10 and no artifact can post-date
it.** It tabulates all three §3.1a obligations, marks the refused one "REFUSED IN
TERMS", and closes "**No code change follows from this entry.**" If a finding's
remedy would delete or reverse text E6 ratifies, grep the errata for that clause
before acting: that is review 28's MED-2 repeating, where I briefed an executor
to reverse a user-authorized decision and only its refusal stopped me. The root
cause was a **dropped qualifier in my own restatement** — which is why this
section states the rule in full and tells you to verify it at the source.

If you believe a user authorization is itself mistaken, **say so and stop.** Do
not design around it, and do not treat any artifact or brief as authority to
reverse it.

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


# Charter errata — `onstack-3a-ii`

**Read this with `phase-charter-round-13`. The charter is frozen, so defects found
in it after freezing are corrected here rather than by editing it.** Every entry
names the charter coordinate, the defect, the correction, and the measurement.

An erratum is **not** a charter revision. It changes no phase's goal, scope,
ordering or deferral list — it corrects a citation or a statement of fact the
charter got wrong. Anything that would add, split, merge or re-scope a phase is a
revision, needs the user, and does not belong in this file.

---

## E1 — The charter's four `CR 603.7` citations all name a range the Comprehensive Rules do not contain

**Raised by:** phase 1, review round 12 (MED).
**Status:** correction below is authoritative; the charter text is unchanged.

**Charter coordinates — all four of them:**

| coordinate | context | why it matters |
|---|---|---|
| `:928` | §0's governing warrant | the warrant three phases inherit |
| `:1459` | "CR 113.8 with CR 603.7d–g for an ability" | |
| `:2398` | **inside phase 3's Goal** | a phase-3 executor plans from this |
| `:2762` | **inside phase 4's verification plan** | a phase-4 executor verifies against this |

**Measured, by the orchestrator, at charter round 13:**

```
grep -cE "603\.7d.g"  phase-charter-round-13   ->  4
grep -cE "603\.7d.f"  phase-charter-round-13   ->  0
grep -cE "603\.7"     phase-charter-round-13   ->  4
```

So **every** 603.7 citation in the charter is the wrong range; there is no
correct one to compare against.

**The correction.** The governing spelling is **`CR 603.7d-f`**.

The Comprehensive Rules spell `603.7d–f` and **no other `603.7` range** — six
occurrences — and five of those six are the identical sentence, which is the one
these citations stand in for:

> "To determine the controller of a delayed triggered ability, see rules
> 603.7d–f."

That sentence is the **closing sentence of CR 113.8**, which the charter co-cites
at `:1459` and `:2762`. So the corrected chain `CR 112.2 + CR 113.8 +
CR 603.7d-f` reproduces CR 113.8's own cross-reference instead of paraphrasing
it.

**The trade, stated because it is real and a planner should not rediscover it.**
`CR 603.7g` exists and *does* assign a delayed triggered ability's controller, so
`d-f` omits a subrule that is on-topic. That omission is **WotC's own in their
cross-reference**, not an engine error, and the assertion these citations support
— that a spell or ability on the stack always has a controller — does not depend
on the endpoint, since `603.7g` assigns one too. Cite what the rules cite.

**Use the ASCII hyphen (`603.7d-f`).** That is this repo's convention for CR
ranges (`CR 601.2g-h` ×59, `CR 601.2f-h` ×36; ASCII hyphen 602 vs en-dash 68
repo-wide), even though the rules text itself uses an en-dash.

**Already done in code:** phase 1 round 11 (`f90446ddd`) swept all 33 code sites
from `603.7d-g` to `603.7d-f`. This erratum exists because that sweep was scoped
to the repo and the charter is a run artifact — the completeness check was
scoped to the artifact class being edited rather than to everything that ships,
and the charter ships to three remaining phases.

**Still outstanding, deliberately, and not this erratum's business:** five
*pre-existing* citations of the same class sit outside phase 1's scope —
`CR 603.7a-c` ×4 (`fathom_seer_morph.rs:2715`, `:2941`, `:3282`;
`oracle_ir/snapshot_tests.rs:1267`) and `CR 603.7a-b` ×1 (`oracle.rs:6996`).
Measured unchanged at `PHASE_BASE_SHA` and at the candidate, in four files
outside the 50-file span. A standalone cleanup, not charter work. Note that
`CR 603.7a/b` and `CR 603.7d/e` are **alternations**, a conforming repo form with
767 instances — not range candidates.

**⚠ If you verify any of this by grepping the rules, read this first.**
`docs/MagicCompRules.txt` is **gitignored and therefore not shared between
worktrees**, and the copies on this box are different *releases*:

| copy | date | bytes | md5 | `^603.7g` at |
|---|---|---|---|---|
| `/home/rajah/git/phase/docs/` | 2026-09-06 | 977822 | `fb8bffb1…` | 2631 |
| `.claude/worktrees/onstack-3a/docs/` | 2026-09-28 | 977752 | `89cb0227…` | 2633 |

A uniform two-line offset through 603.7's subrules. **Both copies spell only
`603.7d–f`**, so this erratum is release-independent — which is the claim to
carry. A `MagicCompRules.txt` line number is not portable here: cite the rule
number and quote the sentence.

---

## E2 — A2's module-scope statement is correct; the census's residual contradicted it

**Raised by:** phase 1, review round 12 (MED).
**Status:** no charter defect. Recorded so a later planner does not "fix" the
charter to match the census.

`phase-charter-round-13:866-870` states that privatization reds reads **"for
reads outside the defining module only"**, and that a private field stays
readable throughout `crate::types::game_state` **and its descendants**,
including that file's own inline `#[cfg(test)]` modules. **This is right.** Rust
field privacy is module-scoped: a non-`pub` field on `StackEntry` (declared at
`crates/engine/src/types/game_state.rs:21776`) is unreadable via `E0616` from any
module that is not a descendant of its declaring module, and from any separate
crate — which an integration-test target is.

Phase 1's census residual asserted the opposite for reads in
`crates/engine/tests/`, attributing them to phase 3's widening with `E0308` as
the instrument. That is being repaired inside phase 1. **Where the charter and
the census disagreed, the charter was correct** — so a later phase should treat
A2 as governing and should not reconcile toward the census's pre-repair wording.

### E2a — the error codes, measured against rustc rather than reasoned about. **Phase 2 planner: read this.**

Phase 1's round-14 executor compiled the four cases against **rustc 1.98.1**
instead of arguing from memory. Results, because the distinction decides which
compile error phase 2 should expect at which kind of site:

| site shape | privatization produces |
|---|---|
| **read** of the private field, from a same-crate **non-descendant** module | **E0616** |
| **assignment** to it, same place | **E0616** — the *same* error as a read |
| either, from a `--test` target (a separate crate) | **E0616** |
| either, from a **descendant** module of `crate::types::game_state` | **compiles clean** — privacy does not bind |
| **struct literal** naming the private field | **E0451**, a *different* error |

Two consequences a phase-2 planner should not have to rediscover:

1. **Reads and writes are not distinguishable by error code.** Any plan that
   expects to triage phase 2's compile wall into reads-versus-writes by reading
   `E0616` versus something else will not be able to. They are one population at
   the compiler.
2. **Phase 2's own scope is the `E0451` population, not the `E0616` one.** Phase
   2 is chartered over *construction* sites, and a struct literal naming a
   private field is `E0451`. The `E0616` reads and writes are the *collateral*
   wall privatization raises elsewhere — which is exactly what E2 above is about,
   and why mis-attributing them to a later phase would have surprised phase 2 at
   compile time rather than at planning time.

---

## E3 — The §3.1a bare-`PlayerId` reader is NOT a goal exception; the accepted chain already contains one

**Raised by:** charter revision cycle 3's review (MED-2). **Status:** correction
below is authoritative over `phase-charter-revision-1-round-3`'s §3.1a framing.
No user decision is required and none was sought.

`phase-charter-revision-1-round-3` §3.1a authorizes a new accessor member
returning a bare `PlayerId`, and frames it as an **"Authorized exception"** to
phase 1's goal at `phase-charter-round-13:1022-1029`:

> the controller becomes readable only through an `Option<PlayerId>`-returning
> family … **Every read site therefore becomes `Option`-shaped here.**

**That framing overstates what is happening, and the understated version is the
stronger one.** No exception is being made, because the goal sentence is already
not literally true of the **accepted chain**:

`crates/engine/src/types/game_state.rs:21893` is
`pub fn controller_for_unwidened_representation(&self) -> PlayerId { self.controller }`
— a landed, reviewed, accepted bare-`PlayerId` reader of the governed field on
`impl StackEntry`. Its own rustdoc at `:21872-21892` states:

> DEFERRED: every caller is a representation destination that widens to
> `Option<PlayerId>` later, and **ALL SEVEN widen in PHASE 3**

So seven call sites of a bare-`PlayerId` reader of this field did **not** become
`Option`-shaped in phase 1; their widening is deferred to phase 3 by that
function's own declaration. §3.1a's proposed member is structurally identical:
a bare-`PlayerId` reader on the same `impl`, for the same field, whose callers'
widening is deferred to phase 3.

**The correction.** §3.1a's member is the **second member of an existing accepted
class**, not a novel amendment to phase 1's goal. Read the goal sentence as
governing the *accessor family's* shape and the *default* disposition of read
sites, with declared, phase-3-deferred bare-`PlayerId` readers as a class the
accepted chain already admits. `resolving_object_controller`
(`crates/engine/src/game/stack.rs:1501`) is a second bare-`PlayerId` surface,
weaker as precedent because it totals internally under a 5-P warrant.

**Why this matters beyond wording.** A later planner reading "Authorized
exception" against a frozen goal must conclude either that a goal amendment was
performed without authorization — which the errata's own opening reserves to the
user — or that the framing is wrong. It is the framing. Recording this closes
the question rather than leaving a planner to re-raise it.

**The general form, because this is the second time it has resolved a blocking
question in this phase.** Before treating a frozen-charter sentence as a
constraint that must be excepted, **check whether the accepted chain already
violates it.** The first instance was phase 1's Scope-rule parenthetical, which
the landed candidate had already exceeded (compiler-forced) long before anyone
noticed. A frozen document's literal text and the work it has accepted can
diverge; where they do, the accepted work is the better evidence of what the
charter means — and ratification is a smaller act than exception.

---

## E4 — The charter's `phase-llm` expectation is FALSE: that crate holds constructions

**Raised by:** charter revision cycle 3's review (MED-4), a fact nobody recorded
across three revision cycles. **Status:** measurement below is authoritative.
**Phase 2 planner: read this.**

`phase-charter-round-13:2281-2285` says of phase 2's scope:

> `crates/phase-llm` is absent **by measurement rather than by oversight, if this
> phase's own measurement agrees with phase 1's**: it is expected to hold readers
> (phase 1) and no constructions, and the plan reports the measurement rather
> than inheriting the expectation. If it does hold one, the scope extends by it as
> a compiler-forced path.

**Measured by the orchestrator at `889a1ffcd`, in the implementation worktree:**
`crates/phase-llm/src/game_decision.rs` contains `StackEntry` struct literals
naming the governed field — `controller: PlayerId(0)` inside
`engine::types::game_state::StackEntry { … }` literals opening at approximately
`:1561` and `:1711` — both inside the `#[cfg(test)] mod tests` opened at `:445`.
`phase-llm` is a separate crate from `engine`, so privacy binds and each is an
**`E0451`** at privatization per E2a.

**So the expectation is false: `phase-llm` holds constructions.** The "readers"
half of the expectation does hold — `:181` is
`entry.controller_for_unwidened_representation().0`, a routed read.

**This is an erratum and not a revision for one reason:** `:2284-2285`
self-heals, extending phase 2's scope by that path as a compiler-forced path, so
no phase's goal, scope rule, ordering or deferral list needs editing. Phase 2's
phase-fit cell does not move either — T1 = 1 still fails the conjunction, and
T2 ≈84 → ≈85 still fires.

**What a phase-2 planner must do with it:** report the measurement as the clause
requires, treat `crates/phase-llm/src/` as a compiler-forced construction path,
and do **not** inherit the expectation. Do not re-derive the measurement from the
expectation's wording — that is the mistake the clause was written to prevent and
which three revision cycles nonetheless reproduced by quoting the clause as
"standing verbatim" without measuring its subject.

---

## E5 — Orchestrator coordinate correction: `ResolvedStackPushCommand.entry`

**Raised by:** charter revision cycle 3's review (LOW-3). **Status:** the
coordinate below is correct; `phase-fit` Entries 145 and 146 are wrong.

`pub entry: Box<StackEntry>` on `ResolvedStackPushCommand` is at
`crates/engine/src/types/resolved_commands.rs:`**`1378`**, not `:1377`. Read:
`:1375` is `pub struct ResolvedStackPushCommand {`, `:1376-1377` are its doc
comment ("Boxed because `StackEntryKind` embeds a whole `ResolvedAbility`, which
/ would otherwise widen every `ResolvedRulesCommand` in the journal."), and
`:1378` is the field. The orchestrator asserted `:1377` in `phase-fit` Entries
145 and 146, and `phase-charter-revision-1-round-3` inherited it from there in
three places.

**The substance is untouched** — the field is `pub`, so a separate-crate test
target reaches it with no visibility change, which is what the claim rests on.

**And there is a second such field, which strengthens the argument:**
`crates/engine/src/types/resolved_commands.rs:1576` is another
`pub entry: Box<StackEntry>`, on `ResolvedStackRemovalCommand` (`:1573`). So the
publicly-reachable-receiver property holds for **two** command types, not one.

**Why this is worth an errata entry rather than a silent fix.** It is the fourth
consecutive revision cycle in which a coordinate attached to a correct finding
was wrong, and this one originated with the orchestrator and propagated into a
governing document through two cycles of review before being caught. Coordinates
in orchestrator-authored process records are **anchors to find, not addresses to
trust**, and any agent handed one should re-resolve it by content before relying
on it. Every brief in this run now says so; this entry is the instance that
proves the instruction is load-bearing rather than decorative.

## E6 — RATIFICATION: the mechanically-armed `BUCKET_A_ROUTED` register satisfies §3.1a's "name the three call sites" obligation

**Authorized by the user on 2026-11-10**, on review 25's finding. This is a
ratification, not an exception, and it changes no code.

### What the charter requires

`phase-charter-revision-1-round-3`, the **Authorized exception** blockquote
(verified verbatim; the phrase wraps across a line break in the source, which is
why a single-line grep for it returns zero):

> **Authorized exception.** Phase 1 may add **one** `pub` payload-level reader on
> `impl StackEntry`, returning `PlayerId`, whose sole admissible caller class is
> *an instrument whose own declared behaviour requires the payload because
> observing the `Option` destroys it*. Its rustdoc must name that class, name the
> three call sites, and state that any further caller is an adjudication and not a
> routing.

Three obligations. As implemented in `crates/engine/src/types/game_state.rs`'s
`controller_for_unwidened_instrument`:

| obligation | status | the rustdoc's own words |
|---|---|---|
| 1 — name the class | **MET** | "THE ONE ADMISSIBLE CALLER CLASS, stated as a CLASS and not as a list." |
| 2 — name the three call sites | **REFUSED IN TERMS** | "DELIBERATELY NOT AN ENUMERATION OF THE CALLERS, and that is a repair rather than an omission." |
| 3 — further caller = adjudication | **MET** | "ADJUDICATION against that class", "never a routing" |

### What replaced obligation 2, and why it is stronger

The three sites are carried by `BUCKET_A_ROUTED` in
`stack_entry_controller_classification_census.rs` as string constants, armed by
the test `bucket_a_is_empty_of_undeclared_members`. Enumerated (not counted —
counting this population returned **6** because a bare grep sweeps up the
definition, two rustdoc mentions and two census string constants), the real
production call sites are exactly three:

```
crates/phase-ai/src/planner/mod.rs:3208     .controller_for_unwidened_instrument()
crates/phase-ai/src/tactical_gate.rs:8443   Some(announcement.controller_for_unwidened_instrument())
crates/phase-ai/src/tactical_gate.rs:8659   Some(announcement.controller_for_unwidened_instrument())
```

**The substitution is a mechanically checked register in place of a prose list.**
A prose roster is this run's single most frequent defect class: it produced round
24's MED, where `replace_controller`'s rustdoc enumerated its call sites as an
exhaustive roster and the roster omitted two of ten. A register fails a test when
it drifts; a prose list fails silently and is discovered by a reviewer three
rounds later, if at all.

### Why ratification rather than exception

**E3's "general form" paragraph is the governing template** — when the accepted
chain already contains something a `must` would forbid, *"check whether the
accepted chain already violates it … ratification is a smaller act than
exception."* Here the chain does not violate the obligation's **purpose** (that a
reader can find every admissible caller and that an inadmissible one is
detectable); it satisfies that purpose by a stronger instrument than the one the
charter happened to name.

**Scope of this ratification, stated narrowly so it cannot be read as a general
licence:** obligation 2 of §3.1a's Authorized exception is satisfied by a
register that (a) enumerates the sites as data, and (b) is armed by a test that
reds when the real population and the register disagree. It does **not** license
dropping obligations 1 or 3, which are prose statements of a rule and have no
mechanical equivalent; it does **not** license replacing any other chartered
prose obligation with a register absent its own ratification; and it does **not**
license a register that is present but unarmed.

**No code change follows from this entry.** `controller_for_unwidened_instrument`'s
rustdoc stands as written, and phase 1's acceptance is no longer blocked on this
point.

## E7 — E5 EXTENDED to transcribed code fragments, with a quotation-vs-concept discriminator

**Authorized by the user on 2026-11-10.** E5 previously covered transcribed
`file:line` anchors only. It now also covers transcribed code **fragments** —
but only under the discriminator below, which is the whole content of this entry.

### Why the discriminator is mandatory rather than a refinement

A naive extension to "any transcribed fragment" generates overwhelming false
positives, measured rather than estimated. In
`crates/engine/tests/integration/spell_controller_is_derived.rs` the spelling
`entry.controller` appears **18 times on 17 lines** (control
`entry.controllerZZ` → 0) and exactly **one** is falsified — the wrapped
transcription of `FilterContext::from_source_with_controller(entry.id,
entry.controller)`. The other **17 name the concept** ("the by-default
`entry.controller` site", "P0's `entry.controller` reading") and remain true.
Across `crates/` the same spelling is **71 occurrences on 70 lines**. So an
undiscriminated rule would file ~17 false findings in a single file and ~70
across the tree, which is worse than the gap it closes.

### The discriminator

A transcribed fragment is **in scope for E5** when it is presented as a *literal
quotation of code that exists somewhere*:

- a backticked **expression or call** offered as the text of a real site —
  `` `entry.controller != proposer` ``, `` `FilterContext::from_source_with_controller(entry.id, entry.controller)` ``
- any fragment inside an **instruction to act** — `REVERT-PROBE: delete the
  `X` filter`, "drop the `X` conjunct", "replace `X` with …". **These are the
  highest-severity members and the reason this entry exists**: review 25 found
  two revert probes instructing a future agent to delete a string the span had
  already removed, so the instruction could not be followed as written.

It is **out of scope** when the fragment names a *concept, field, or symbol*
rather than quoting a site's text:

- a field or symbol named as itself — "the `entry.controller` field", "widening
  `entry.controller` to `Option`", "P0's `entry.controller` reading"
- schematic or AST notation that was never literal source — most of the **109**
  never-resolving fragments in this run's whole-span sweep are this.

**Rule of thumb that decides the ambiguous cases:** ask whether a *mechanical
substitution* of the current spelling would be correct. If yes, it was a
quotation and is in scope. If substituting would produce nonsense or a worse
sentence, it was a concept and is out of scope.

### The repair this entry mandates, which is NOT re-quoting

**A falsified transcription is repaired by restating it as a concept, never by
substituting the new spelling.** Substitution resets the clock — the next phase
rewrites the same call and mints the next round's finding. Round 25's F2 is the
worked example: five falsified transcriptions of `entry.controller != proposer`
were restated as *"the SEAT CONJUNCT in `entry_publishes_pin_slots` — the one
that refuses an entry controlled by a seat other than the proposer"*, and the
executor was explicitly instructed not to write
`controlled_by_other_seat(entry.by_default_controller(), proposer)` into the
prose. Verified: the new spelling appears in **0** comments.

### Instrument requirement attached to this entry

**A fixed-string sweep for a transcribed fragment is not a valid instrument on
its own, and its obvious control cannot tell you so.** Comment prose wraps, so a
line-oriented grep returns 0 for a wrapped phrase **and the `…ZZ`-style
whole-pattern control also returns 0** — the pair reads as a clean negative when
the phrase is present. This cost this run **five** defects, two of them inside
review 25's own adjudication, one of which nearly caused a real finding to be
dismissed as fabricated (§3.1a's obligation text, which wraps as "name the" /
"three call sites").

Any sweep run under E7 must therefore:

1. **join the comment run and collapse whitespace before matching**, and
2. carry a **sub-pattern control** — one bare token from the middle of the phrase
   — because that is the only control that discriminates "absent" from "wrapped".

### What does not change

Phase 3's widening remains the structural closer, and it is strictly better than
any grep: it forces every stale controller claim to a compile error **at the site
it describes**. E7 is the interim rule for the rounds before that lands, and the
standing warning carries — the cheap mistake is to fix the type error and leave
the sentence above it describing the old world.

## E8 — The charter's `phase-server` verifier premise is FALSE IN BOTH DIRECTIONS, and §6's scope cell is `101`, not `≈84`

**Authorized by the user on 2026-11-16.** Two corrections of fact, both
established during the phase-2 plan review and both re-measured before entry.
Neither adds, splits, merges or re-scopes a phase, so both are errata rather
than a revision — the errata file's own test.

### E8a — claim 6's premise: the crate IS locally buildable, and CI is NOT its verifier either

The charter states, at `:2322-2323` and in the surrounding claim-6 material at
`:903-918`, that `phase-server` cannot be built locally and that CI is
therefore the verifier of its `StackEntry` construction. Both halves are false:

1. **It builds locally.** The phase-2 planner's probe B compiled it as part of
   `cargo check --workspace --all-targets` (exit 0, every unit compiled).
2. **CI does not verify that site either**, because the construction is never
   compiled by anything. Measured at `PHASE_2_BASE`
   `c745810c1c268feefc2a6dc1cba72601face8939`:

   unit: occurrences | scope: `crates/phase-server/src/` | KEY: `grep -rn`
       `#[cfg(any())]` at `main.rs:9252`, `:13351`, **`:13436`**
       the crate's ONLY `StackEntry {` literal opens at **`:13464`**, under the
       `:13436` gate, with its `controller:` field at `:13467`
   `cfg(any())` is the canonical permanently-false predicate, so the enclosing
   item — a `#[tokio::test]` — is stripped in every configuration.

**Consequence the charter must not keep asserting:** one of phase 2's edit
sites has **no mechanical verifier at all**, and a commit message naming CI as
its verifier would assert a verification that does not exist. The site is
rewritten blind and must be declared as such. A second site is in the same
position for a different reason — `engine-wasm/src/lib.rs:6892`, whose
`cfg(all(test, target_arch = "wasm32"))` module is red at base with eleven
pre-existing unrelated typeck errors, so privatization could not report it as a
red either. **Two sites, not one.**

### E8b — §6's scope cell: `101`, not `≈84`

Charter revision 1 §6 estimates the phase-2 production scope at `≈84` paths.
Measured **101**, by three independent constructions that agree:

unit: files containing a field-naming `StackEntry` literal, excluding files
under a `tests/` root | scope: `crates/` | SHA: `c745810c1`
  - the phase-2 plan's own key: 179 files − 78 test-root = **101**
  - the orchestrator's: `grep -rlE 'StackEntry[[:space:]]*\{' --include='*.rs' crates/`
    = 180, minus 79 under a `tests/` dir = **101**
  - the plan reviewer's Python brace-matching census with comment/string
    blanking: 179 − 78 = **101**, additionally agreeing with the plan's class
    split **in all twelve classes** and on the 565 explicit / 80 shorthand
    spelling split — membership agreement, not merely totals.

**This moved no gate verdict** and is recorded for that reason as much as any:
T2 fires at both 84 and 101, and the phase-fit conjunction fails on T1 = 1
either way, so phase 2 stays single-phase. An estimate that drifts without
changing a decision should still be visible, because the next reader cannot
tell a harmless drift from a decision-bearing one without the figure.

### Why this is errata and not a revision, stated so the classification is checkable

Neither correction changes a goal, a scope boundary, a phase ordering, or a
deferral attribution. E8a corrects a statement of fact about what verifies a
site; E8b corrects a cardinality estimate. Both are the "corrects a citation or
a statement of fact the charter got wrong" case.

### Why it was entered rather than left to the plan

The phase-2 plan already carries both corrections internally (its V15 and §13
step 13). That is not sufficient: the false premise would remain unmarked in a
**frozen** document that the phase-3 and phase-4 planners still read, at the two
coordinates named above. **E4 exists precisely because a false charter
expectation survived three revision cycles by being quoted rather than
measured.** This entry is that failure mode caught one cycle earlier.

### Provenance, and what is NOT established here

E8a's `cfg(any())` coordinates and the construction's position were re-measured
by the orchestrator. E8b's 101 was reproduced by the orchestrator independently
of the plan. **Not established here:** the figure *eleven* for
`engine-wasm`'s pre-existing errors, which cannot be had without a
`wasm32-unknown-unknown` build — its MECHANISM was corroborated statically
(14 `WaitingFor::` and 3 `CardFace` references inside the brace-matched block
`lib.rs:6287-7911`) but the count is labelled unverified, and no claim in this
entry depends on it. Per E7, the two-site consequence above is keyed to the
mechanism, not to that cardinality.

---

## E9 — Charter revision 5's "D-FENCE-ADMIT adds no unit" clause (§5, phase 3-i) is FALSIFIED by measurement, and 3-i's T1 band at `:1252` loses its carry-forward warrant with it

**Raised by:** phase 3-i's plan review loop — round 1 BLOCKING 2, round 2 BLOCKING 1,
round 3 M1 (`phase-3i-plan-review-round-1`, 99 lines; `-round-2`, 156; `-round-3`, 104).
**Status:** correction below is authoritative on the clause it names; the charter text is
unchanged. **This is an E1-E5-class entry, not an E6-E8-class one.** The user authorized
*that this entry be written* (2026-11-21) — a process decision about where the finding gets
recorded. **The user did not review, decide or ratify its technical content**, which rests
entirely on the three review rounds' measurements and on the re-measurement below. Measured
discriminator, not asserted: `grep -n 'Authorized by the [u]ser' phase-charter-errata`
returns `:275`, `:347`, `:430` — inside **E6, E7 and E8** and nowhere else (the `[u]` keeps
this line from matching its own pattern, so filing this entry does not add a fourth hit). So
a later agent may correct this entry on measurement, exactly as it may correct E1-E5, and
needs no user decision to do so.

**The charter coordinate, with the document named** — "the charter" is three documents and a
bare line number is not a citation:

`phase-charter-revision-5` (**2550 lines, md5 `46397b7bfe1fc5a2c9e1b49449aebe89`**, paired
verdict `phase-charter-revision-5-review-round-4`, 106 lines, **CLEAN — loop converged**),
**`:1259-1261`, inside §5 (722-1266) = phase 3-i's own section** (section map from
`grep -n '^## '`: §5 = 722-1266, §6 = 1267-1387 (3-ii), §7 = 1388-1501 (3-iii), §8 = 1502-):

> **"D-FENCE-ADMIT adds no unit: it is the same mechanic's third destination declaring
> absence, and it is the decision the other two already carry."**

**The clause is revision 5's own addition and exists in no other charter document.** Measured
over the three named documents plus revision 4: `grep -c 'other two already carry'` →
`phase-charter-round-13` (3111 / `c675ebc4864513e4d1f2665c06765981`) **0**,
`phase-charter-revision-1-round-3` (1631) **0**, `phase-charter-revision-4` (1816 /
`b91abddbf8530283460aeffb9c66703e`) **0**, `phase-charter-revision-5` **1**. (`grep -c
'adds no unit'` returns **0 even in revision 5** — the clause line-wraps between "no" and
"unit". An unanchored single-line grep cannot find this clause; search for
`other two already carry`.)

**So "frozen-charter clause", as rounds 1-3 and the plan all call it, is right about its
governing force and loose about its document.** Revision 5's review loop closed at round 4
(the last) with a CLEAN verdict, so the clause governs; but it is **not** in the frozen
charter `phase-charter-round-13`, and an agent who goes looking for it there will find
nothing and may conclude the finding is unfounded. E9's subject is a **revision-5** clause.

### The correction: both halves of the clause fail, each on its own measurement

**1. "The decision the other two already carry" is false — the two serde surfaces are forced
in OPPOSITE directions.** Re-measured by me in
`/home/rajah/git/phase/.claude/worktrees/onstack-3a` at
`ce36259618e94c4dd6854ae3c524b073585140cd` (porcelain 0):

| surface | declaration | today's missing-key admission |
|---|---|---|
| `StackEntryDisplay.controller` | `crates/engine/src/game/derived_views.rs:133-134` — bare `#[serde(default)]` above `pub controller: PlayerId` | decodes to `PlayerId::default()`. `PlayerId(pub u8)` derives `Default` (`crates/phase-ast/src/types/player.rs:27-31`), so that is **seat 0** — a *wrong answer*. Widening replaces a wrong answer with absence |
| `StackResolutionEntryFence.controller` | `crates/engine/src/types/game_state.rs:21353` — **no serde attribute** (only `target_pins` and the legacy pin carrier have one) | `missing_field` — a *refusal*. Widening replaces a refusal with absence |

Those are opposite directions. An axis forced in opposite directions at two destinations by
two measured facts is not an axis one of them "already carries." The plan's serialize-side
half measures the same asymmetry from the other end (`phase-3i-plan-revision-3:1553-1559`,
§4.1 ground 4; the as-reviewed wording is `phase-3i-plan:294`: *"it is treating one axis as
uniform when the measurement says it is not"*), and the fence has **no client mirror at all**
— `git grep -c 'StackResolutionEntryFence' -- client crates/engine-wasm` → **exit 1**, which I
reproduced.

**2. "The same mechanic's third destination" cannot carry the sizing conclusion, because the
charter's own lockstep warrant is type-scoped and a decode admission is not a type.** The
warrant is in the same paragraph, `phase-charter-revision-5:1254-1255` (§5): the nine paths
*"cannot change shape independently because each one's type **is** the accessor's return
type."* D-FENCE-ADMIT is a **decode-admission decision**, not a type, so the warrant does not
reach it. It has its own production entry point, which I resolved: `PersistedGameState`'s
`Deserialize` (`game_state.rs:16625-16641`), whose un-enveloped `Raw` arm calls
`decode_persisted_resolution_state` at `:16637`, reaching
`StackResolutionSession.entries: Vec<StackResolutionEntryFence>` (`:21571`). The charter
itself enumerates **three independently choosable branches** for it (α / β / γ, `:985-989`,
§5) and expressly declines to pick one (`:991-1000`) on the measured ground that the struct
supplies no convention (`CMD-FENCE-OPT` → 0 of 7). A decision with its own entry point, its
own branches and no governing convention is an axis that varies independently of the widening.

### The consequence for the band at `:1252` — and a sharpening of how the plan states it

3-i's T1 band is `phase-charter-revision-5:1252`, **inside §5**: *"T1 = 1 under the charter's
unit definition, 2 under the strictest alternative reading."* It is the first sentence of the
same paragraph the falsified clause ends.

**The precise relation, which is not quite the one `phase-3i-plan-revision-3` states — and
that plan states it at FOUR sites, not one.** The formulation sits at §6.2 (`:1548-1550`) and
is restated at §0.6, at §9 and at §10 item 6; the count and the sites are measured in
`phase-3i-plan-review-round-4-addendum:33`, not asserted here. Those sites say the charter
*"computed `1 or 2` on the stated premise that D-FENCE-ADMIT adds no unit."* Enumerating a
plan's sites is not a charter erratum's job, and this entry prescribes no plan edit — but a
planner repairing the plan from this entry alone would under-repair by three. Measured: the
band sentence is **carried verbatim from `phase-charter-revision-4:907`**, where
D-FENCE-ADMIT did not exist in the document at all
(`grep -c 'FENCE-ADMIT'` → revision 4 **0**, revision 5 **37**). So the band was not derived
*from* the clause — it predates it. Revision 5 added the decision row **and** appended the
clause to the band's paragraph, and the clause is therefore the **warrant for carrying the
`1 or 2` band forward unchanged across the arrival of a new, independently branchable
decision.** Falsifying the clause removes that warrant. The correction is the same in effect
and stronger in kind: **the band at `:1252` is not re-derivable over revision 5's own decision
set, and falls with its warrant.**

**Corroborated on re-measurement, not on discovery:** `phase-3i-plan-review-round-4-addendum`
independently re-measured every claim in this entry's correction and endorsed it (*"I re-measured
every claim in your correction myself. All of it holds, and the mechanism is sharper than you
stated"*) — but this entry (2026-11-21 22:35:05) predates both the round-4 report (22:37:52)
and that addendum (23:52:31) and is the **origin** of the correction, which reached round 4
only by the orchestrator's mid-flight relay, so that is independent **verification of this
entry's measurements**, not independent discovery of its finding.

**This entry states NO replacement T1 figure.** `phase-3i-plan-revision-3` reports **4**;
round 3 judged **3** the better reading and graded the application rather than the count; the
orchestrator re-adjudicates the figure per phase. A later planner must re-derive T1 and must
not read `1 or 2` off `:1252` as still-warranted.

### THE PHASE-FIT GATE VERDICT IS UNAFFECTED — this correction destabilises nothing

**T2 = 9 < 13 is the binding term, so the conjunction FAILS at every T1 in the record; margin
4 paths; no decomposition; no recursion.** The set **(1, 2, 3, 4, 7)** is **this entry's own
union over the readings in discussion** — neither cited source states it, and it is NOT
attributed to the charter. Measured: the charter sentence below covers only *"both readings"*,
i.e. **1 and 2**; the one enumeration in the run's record,
`phase-3i-plan-review-round-3:5` (104 lines), reads *"conjunction FAILS at every T1 (1, 2, 4
or 7)"* — **without 3**. The union over them is safe in the conservative direction only
because T2 = 9 < 13 binds at every T1 regardless, which is what the next sentence turns on.
**What the charter itself says**, in the sentence immediately after the falsified clause
(`phase-charter-revision-5:1263-1264`, §5 — two lines, because it wraps after *"so no"*, the
same wrap class flagged at `:32-35`): *"**Conjunction: FAILS under both readings — T2 = 9 < 13.**
T2 is the binding constraint, so no unit-count argument can re-fire it. **No recursion.**"*
§8's sensitivity table (`:1531-1541` — lead at `:1531`, the seven rows at `:1535-1541`; note
`:1543` is the *next* paragraph, *"Why the check is robust"*) checks seven arrangements,
**including D-FENCE-ADMIT's own (γ) branch** at `:1541`, and 3-i's T2 stays 9 in it;
`:1553-1565`, also §8 (1502-1572), enumerates that no finding of any round adds a scope path,
R3-A/D-FENCE-ADMIT included — the enumeration ends at `:1565` and `:1566` is blank. The
figure has been derived independently four times (charter rounds 1-3 plus
`phase-3i-plan-review-round-3:5`). **A T1 correction cannot move a verdict whose binding
term is T2.** Nothing here asks that any charter sentence be edited or reversed, and nothing
here is a revision: no phase's goal, scope, ordering or deferral list moves.

### The transferable lesson — why a frozen clause went unexamined through three revisions

**A near-verbatim reproduction of charter prose without quotation marks is indistinguishable
from authored prose.** `phase-3i-plan:879-880` reproduced this charter paragraph's closing
sentence word-for-word as the plan's own bolded assertion — and marked the round-13 quotation
*inside* the same reproduced paragraph while leaving the enclosing charter prose unmarked.
From there: revision 1 (`:1157-1159`) quoted it as *"revision 0's §6.2 said"* and deleted what
it believed was its own sentence; revision 2 (`:1380`) dropped it and again attributed it to
*"revision 0's"* §6.2; and three successive revisions plus two review rounds handled a
frozen-charter clause without once asking whose it was. Round 3 was the first to ask.

**This is the same failure shape as a bare line number standing in for a citation**: both
discard the one piece of provenance that would have forced the question — which document a
sentence belongs to. **Reproducing a governing document's prose without quoting it is a
defect even when the reproduction is accurate**, because accuracy is precisely what makes the
provenance unrecoverable. Quote and cite, or paraphrase visibly; never reproduce.

### Two separate observations, measured, deliberately NOT generalised

1. **`phase-charter-revision-5:53` (§0) names two of the three user authorizations.** It
   reads *"**E6 and E8 are user authorizations**"*; the grep above returns **E6, E7 and E8**.
   Nothing in revision 5 turns on it — the sentence's work is that nothing in the document
   requires reversing a user authorization, which holds for all three — and
   `phase-3-planner-inputs:14-18` separately states the governing set as E1-E7, stale on E8.
   Recorded because this run has mislabelled errata authority more than once and the next
   agent should read the authority set off the grep, not off any prose enumeration.
2. **Phase 3-iii's band is a different band and is NOT in scope here.**
   `phase-charter-revision-5:1489`, **inside §7 (1388-1501)**, reads *"T1 = 1 under the
   charter's unit definition, up to 7 under the strictest possible reading"* — `1 to 7`, not
   3-i's `1 to 2`, and D-FENCE-ADMIT is not its subject. §6 (3-ii, 1267-1387) has its own
   T1/T2 paragraph, unmeasured by this entry. **Mis-attributing `:1489` to 3-i is round 3's
   M1 and was the orchestrator's error before it was the plan's**; near-identical sentences in
   parallel sections, differing by one number, are invisible to attention. This entry makes
   no claim about §6 or §7, and a later agent finding the same defect shape there must measure
   it and record it separately rather than extend this entry to it.

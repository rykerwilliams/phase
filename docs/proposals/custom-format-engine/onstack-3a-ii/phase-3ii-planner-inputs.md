# Phase 3-ii planner inputs — run `onstack-3a-ii`

## ⚠ 0. WHY THIS FILE LIVES HERE AND NOT IN THE SCRATCHPAD

The first version of this file was written to the session scratchpad and **was deleted
when the session ended** — along with the Step 6 manifest, the measurement brief, the
fix-round brief, and the checkpoint commit draft. The scratchpad is session-scoped. The
run record under `.git/engine-implementer-runs/` is not: it survived at 33,816 lines
with every governing document intact.

**The lesson is sharper than "keep backups": I had a durable store available and chose
the ephemeral one for the single category of content that is GUARANTEED to outlive the
session — carry-forward intended for a later phase.** Of the five lost files, four cost
nothing (the commit draft is recoverable with `git log -1 --format=%B`; the manifest and
briefs were one-time). This one had to be rebuilt. It is rebuilt **from the phase-fit
record and from fresh measurement**, not from recollection — which is the only reason it
was recoverable at all, and is what the record is for.

Anything a later phase needs goes in this directory. Nothing durable goes in the
scratchpad.

---

## 1. ⚠ HARD FLAG — every coordinate the charter gives for a file 3-i touched is STALE

Charter revision 5's §6 was written **before 3-i landed**. Measured, in the census file
alone: the charter names the two prose claims at `:858` and `:914`; the shipped
occurrences are at `:825`, `:873`, `:929`, `:945`, `:950` — roughly **+15 drift**. The
charter's `StackEntry.tsx` coordinates (`:212`, `:215-218`) likewise predate 3-i, which
left that file alone, so they may hold — but that is an assumption, not a measurement.

**Re-derive every §6 coordinate by SYMBOL against the shipped tree before using it.**
Three coordinate sets can exist for one site — base, compiler-time, and shipped — and
`:858` is simply a fourth: pre-phase.

**And remember the mechanism that produces compiler-time coordinates:** repairs made in
response to a compiler error invalidate the coordinates of the repairs still queued
behind it. A compiler error coordinate is itself a snapshot. Repair a batch bottom-up,
re-derive after each repair, or cite only from the shipped tree.

---

## 2. 3-ii's blast radius, measured on the shipped tree at `45098773a8`

`controller_for_unwidened_instrument` — the bridge 3-ii retires — **11 occurrences in 4
files**:

```text
crates/engine/src/types/game_state.rs:22067          the declaration
crates/engine/tests/integration/…census.rs:825       EXEMPT_DEFINING_MODULE entry
                                      :873 :929      prose
                                      :945 :950      READER_NEEDLES / key strings
crates/phase-ai/src/planner/mod.rs:3050 :3112        rustdoc prose (V-PROSE-ii)
                                   :3208             A REAL CALL
crates/phase-ai/src/tactical_gate.rs:8443 :8659      TWO REAL CALLS
```

**The charter already names both `phase-ai` paths in §6's scope hints** (`planner/mod.rs`
for the folds plus the two prose claims; `tactical_gate.rs` for "the instrument reader's
two callers"). I checked before filing a finding, and there is none to file.

**✅ SETTLED 2026-11-26 — THE CHARTER'S CLAIM IS CORRECT. All three `phase-ai` call
sites are `#[cfg(test)]`-only.** (Recorded here as unverified until this date; the
resolution is kept together with the reason the first instrument was refused, because
the refusal is the reusable part.)

§6 describes `tactical_gate.rs`'s two callers as **"inline `#[cfg(test)]`-only; counts
under §1's reading X."** The cheap instrument CANNOT settle that, and was refused:
"nearest preceding `#[cfg(test)]`" is `:2263` for callers at `:8443`/`:8659` in a
12,074-line file, and a nearest-preceding-attribute scan **cannot distinguish *inside
that module* from *after it closed***. Same for `planner/mod.rs:3208` (nearest `:2470`).

**Settled by computing the module's actual SPAN** — brace balance from the module's
opening `{`, skipping braces inside line comments, nested block comments, char/byte
literals, ordinary strings and raw strings (`r#"…"#`). Measured at candidate
`e1c2259323`:

    tactical_gate.rs   #[cfg(test)] mod tests          lines 2263-12074  (212 fns)
      :8443  INSIDE  -> test-only
      :8659  INSIDE  -> test-only
    planner/mod.rs     #[cfg(test)] pub(crate) mod tests  lines 2470-8247  (124 fns)
      :3208  INSIDE  -> test-only
      :3050, :3112  INSIDE  -> rustdoc prose, test-only

**The controls matter, because both spans end exactly at EOF — which is ALSO what a
broken brace counter produces.** So: (a) the claimed start lines are literally
`#[cfg(test)]` followed by `mod tests {` / `pub(crate) mod tests {`; (b) both files'
last line is a column-0 `}`, the structural signature of one top-level item closing at
EOF with balance zero; (c) the negative control — line 100 of each file reads
**PRODUCTION**; (d) positive controls, 212 and 124 `fn`s found inside, named. A span
reporting no `fn` inside would have been flagged SUSPECT rather than returned.

Instrument: `scratchpad/cfgtest_span.py` (ephemeral — **the method, not the path, is
what transfers**; the script is ~110 lines of brace-balance with literal/comment
skipping and takes `<file> <line>...`). The compile-based alternative
(`cargo clippy -p phase-ai --lib`, which compiles **without** `--cfg test`) remains the
authoritative settler and was NOT used only because the cargo lock was held by phase
3-i's Step 5 gate at the time; a text measurement with its own boundary controls was
cheaper than queueing ~1h behind it. **If 3-ii wants belt-and-braces before deleting
the method, that compile is the one-command confirmation.**

**CONSEQUENCE FOR 3-ii's SCOPE, which is why this was worth settling:** 3-ii retires
`controller_for_unwidened_instrument` with **no production caller in `phase-ai`** — only
test code and rustdoc prose need updating. Had any of the three been production, 3-ii
would be deleting a method production code uses, which is a materially different change.

**⚠ DO NOT CONFLATE THE TWO BRIDGES — they are different methods and 3-i deleted only
one.** At `PHASE_BASE_SHA` `ce36259618`, `game_state.rs` declared BOTH:

    :21973  pub fn controller_for_unwidened_representation(&self) -> PlayerId   <- 3-i DELETED this
    :22067  pub fn controller_for_unwidened_instrument(&self) -> PlayerId       <- 3-ii's, still present

At candidate `e1c2259323`, `_representation`'s declaration count is **0** and
`_instrument` survives at `:22067`. The names differ by one word and the base's own
rustdoc at `:22026`/`:22043` exists to distinguish them. Every blast-radius figure in §2
is measured on **`_instrument`**.

---

## 3. Chartered to 3-ii, verified present and untouched by 3-i

```text
client/src/components/stack/StackEntry.tsx:210   const liveController = details?.controller ?? entry.controller;
client/src/components/stack/__tests__/StackEntry.test.tsx:583  a REVERT-FAILING comment naming that expression
client/src/components/animation/cardVfx/cardFlightSpecs.ts:101  casterId: entry.controller
```

`StackEntry.tsx:210` still totals an absence into a seat via `??` — that is the §2.1
fail-open going live, and it is 3-ii's by R2/L7. The `cardFlightSpecs` assignment is the
**one** `tsc` error the wire mirror forces; the charter notes it is readable from three
declarations with no build, and that `damageCause.ts` is **not** under `cardVfx/`.

3-i's only client change was `types.ts`'s display-mirror rustdoc. `types.ts:2248` (the
**wire** mirror) is 3-ii's; the two edits are disjoint by declaration and the path counts
once in each sub-phase.

---

## 4. T1 IS FROZEN AT 4 — do not read a band off the charter

**E9 is filed** (`phase-charter-errata:514`). It records that charter revision 5's
"D-FENCE-ADMIT adds no unit" clause — inside §5, 3-i's own section — is **falsified by
measurement**, and that 3-i's T1 band loses its carry-forward warrant with it. **A later
planner must RE-DERIVE T1 rather than read `1 or 2` off the charter.** E9 deliberately
states no replacement figure; it is an E1–E5-class entry, so its technical content may
be corrected on measurement.

3-i held T1 at **4** and did not take the L6 "T1 = 3" move.

**The errata set is a grep, never a recollection:**
`grep -nE '^## E[0-9]' phase-charter-errata` → E1…E9.
**Charter revision 5 states the governing set as `E1–E8` at `:52`, `:171` and `:1890`
and mentions E9 nowhere.** It predates E9 and cannot speak to it. Do not read its
`E1–E8` as excluding E9. The next revision should state the set **as that grep**, not as
a hard-coded range — the sentence at `:1890` exists to record another document being
stale on E8, and is now itself one erratum behind, which is the third iteration of one
failure in one sentence.

**User authority:** `grep -n 'Authorized by the [u]ser' phase-charter-errata` → three
hits, in **E6, E7, E8**. E1–E5 and E9 are **not** user authorizations. Charter `:53` says
"E6 and E8", dropping E7 — read the set off the grep, never off prose. The `[u]` bracket
keeps the command from matching its own publication; **do not "fix" it.**

---

## 5. V-RT3 LEG (b) IS A REWRITE OBLIGATION FOR 3-ii, NOT A POSTURE

Under (γ) the forged payload **never decodes**, so leg (b) **cannot** be written as the
comparison its prose names — it must be a **refusal assertion**, or it passes vacuously.
Both the deferred-row list and the fence rustdoc say so. This is the sentence a 3-ii
planner must actually read rather than skim.

---

## 6. Plan-method findings from 3-i — about HOW to plan, not what to plan

3-i's plan closed at **0 blocking after four review rounds** and still yielded **seven**
defects, four of them findable only by executing. None indicts the review loop; budget
for execution-found defects instead of treating them as review failure.

1. **A defect in what a prescribed edit CAUSES is invisible to review.** Step 3.7 said
   "correct the dangling rustdoc reference"; the natural correction *names the deleted
   symbol in order to say it was deleted*, which is exactly the orphan reference the
   plan's own closure check exists to catch. **State the constraint the correction must
   satisfy, not just the edit.**
2. **A population scoped to the file its author was editing.** The plan measured a
   name-free-referent population over `game_state.rs` — the file it was editing — and a
   seventh occupancy in another file went unmeasured. A population claim must name the
   files searched; prefer a rule to an enumeration.
3. **Forced-repair lists are presumptively incomplete.** §7 step 7.2 enumerated **1 of
   4** forced `E0308`s, and the executor's own verification sweep **agreed** because both
   were receiver-name-shaped. See §7.
4. **Where a plan's RULE diverges from its own EXAMPLE, the rule wins.** Step 8.3's
   example said "drop one roster name"; its rule said "reformulate, do not refresh" — and
   a three-name transcription is a refresh that 3-ii falsifies again. **Inherit the
   reformulation, not the count.**
5. **An audit cell can be wrong and the implementation will inherit it faithfully.**
   `phase-3i-plan-revision-4:939` recorded one destination's "audited surrounding prose"
   as `none` where `:938` recorded the sibling's as audited — and the implementation
   shipped `(controlled by no controller)` as a direct result. Caught at Step 6.
6. **Inter-section contradictions:** §6.10 prescribed an edit §7 never scheduled; steps
   3.8 and 3.9 were mutually exclusive (the more specific governs); §4.3.1 was
   unsatisfiable as literally written (a free `const` cannot live inside an `impl`).
7. **Every Verification Matrix row must name the §7 step that creates it**, and a row
   that says "lands here" must land **both** halves — V-RC's pattern-binding half landed
   and its rendered-text half silently did not.

---

## 7. ⚠ THE INSTRUMENT RULE I LEFT OUT OF 3-i's EXECUTOR BRIEF — put it in 3-ii's

**For "what breaks when this type widens," the compiler's error list is the only
instrument with no reach gap, and no text sweep is.** A receiver-name sweep
**under**-reaches: `(display|details|row|detail)\.controller\b` **structurally cannot
see** `views.stack_entry_details[&a].controller`, because the token before `.controller`
is `]`, not an identifier. A bare `.controller` sweep **over**-reaches by every
`GameObject` / `ctx.` / `trigger.` hit. Both wrong, in opposite directions, from one file.

The plan's enumeration and the executor's verification of it **shared that blind spot,
so their agreement proved nothing** — a second draw from the same blind population. The
comfort of the second measurement is what stops you looking for a third.

**Prescriptions for 3-ii:**
1. Key reach sweeps on the **owning collection and the type**, never on the receiver's
   spelling — the property the receiver cannot change.
2. **A text sweep finds the work; the green tree is the completion criterion.** An
   enumeration instrument cannot enumerate the work its own repairs create.
3. Write forced-repair lists as **presumptively incomplete**, and say so in the step.
4. **Mimic the production instrument when verifying it.** 3-i's 7/7 term-3 tag result
   became meaningful only once the checker collected maximal comment runs and joined them
   the way the census does, instead of grepping per line.

---

## 8. ⚠ RETRACTED — the "15 vs 14" instrument trap is FALSE. Read this before reusing it

3-i's executor reported that a per-line count of the census's passing arms returns **15
for 14 arms**, because one slow arm emits cargo's `"has been running for over 60
seconds"` line before its `... ok`. I found it plausible and wrote it into the process
record, into this file as a rule, **and into the candidate's commit message** — without
reproducing it once.

**It is impossible.** Cargo's progress line reads
`test <name> has been running for over 60 seconds` and **does not end in `... ok`**, so a
pattern anchored on `\.\.\. ok$` cannot match one. Measured: **93** progress lines in the
full leg, **0** matching; the count is **14 raw = 14 deduped** in both the filtered and
unfiltered legs; **14 even unanchored**; **0** census arms crossed the 60-second
threshold. The commit message was corrected by a message-only `--amend` (tree proved
byte-identical, so the measurement transferred).

**The 15 was never reproduced by anyone and its cause is still unknown.** Carrying the
dedup forward as "the safeguard" would have permanently masked it.

**The durable rules, which are better than the one I lost:**
1. **A mechanism handed over by another agent is a CLAIM, not an observation.** Reproduce
   it before writing it anywhere, and above all before writing it somewhere permanent.
2. **Ask whether the proposed cause is CAPABLE of the effect** — here, one look at the
   line's shape settles it with no run at all, and I had that shape available.
3. **Label any figure reported once and never reproduced.** "One party reported 15 on an
   instrument nobody re-ran" is usable; "the raw grep returns 15" is false.
4. Deduping by test name is a harmless habit; it is **not** the safeguard. What makes a
   14 trustworthy is an independently measured expected count with names matching
   one-for-one, the discrimination arm passing in the same run, and the binary reporting
   `14 passed` rather than `0 passed; N filtered out`.
5. The one true point that survives, detached from the false cause: every other
   instrument defect in this run **under**-reported, so a count arriving **above** its
   population is the rarer and more dangerous shape — chase the excess to a reproduced
   cause rather than adding a dedup that hides it.

---

## 9. Match a fixture's isolation to the CLAIM'S FORM

From 3-i's fix round. A differential test's isolation is a property of its **fixture**,
not of its comment.

- An **attributive** claim ("the difference is due to *this* field") tolerates **no**
  confound. 3-i's fingerprint fixture varied `seat` into both `StackEntry::new` and
  `ResolvedAbility::new` (whose 4th parameter is also a `controller`), so its "differing
  ONLY in the controller" comment was false. Fixed by pinning a constant `ABILITY_SEAT`,
  making the isolation structural.
- An **existential** claim ("the stack section is read at all") tolerates confounds that
  are **also witnesses**. The sibling guard varies `source` into three fields, all inside
  the stack entry, so whichever reaches the fingerprint the conclusion follows.

**When a confound can be removed for free, remove it rather than arguing it is
harmless** — the fix is one token, the argument is unbounded and has to be re-made by
every future reader. And "deterministic" and "reached" are different properties:
`assert_eq!(f(b), f(b))` proves the first and **would pass identically over an empty
stack**.

---

## 10. Environment facts — all verified, all re-verifiable in one line

- **Tilt is NOT running on this box and must not be installed**, whatever `CLAUDE.md`
  says. `tilt get uiresource clippy` exits **127** — command not found, not a
  reachability failure. Direct cargo is the governing fallback.
- **`cargo … --workspace` CANNOT RUN here at any commit.** `crates/feed-scraper` →
  default-featured `reqwest` → `native-tls` → `openssl-sys v0.9.116`, and there is no
  `libssl-dev`. Signature: **exit 101 with ZERO rustc diagnostics** — a **cannot-answer,
  never a red**. Use `--exclude feed-scraper` or name packages.
- **`cargo test -p phase-engine` fail-fasts after `--lib`** and never reaches the shard
  holding the second expected failure. `--no-fail-fast` is mandatory.
- **Two engine tests fail at every SHA** from the stale **gitignored**
  `client/public/card-data.json`: a `TurnSegment` shape mismatch, and `unknown variant
  FlipCoin` in binary `integration_3`. **Do not regenerate it** (open user decision; ~99
  MB; read by other sessions). Match by error **kind** — serde renders them inside
  `Error("…")` with **escaped quotes**, so a fixed-string grep for `invalid type: string
  "PostCombatMain"` returns **0**. The `FlipCoin` message embeds the whole `Effect`
  variant list (4111 chars), so any enum change rewrites it.
- **A fresh worktree turns those two failures into two silent passes** — the fixture is
  gitignored, so absent it both tests skip themselves and report `ok`. That is why 3-i's
  candidate was measured in the implementation worktree (declared deviation from
  `SKILL.md:184`). To get both isolation and honest controls, pin one fixture across both
  worktrees by symlink and verify same inode + sha256 with `status --porcelain` still
  empty.
- **Leg 1 is ~58 minutes of pure test execution even fully warm** (`shard_2` alone is
  2130s). Cold is substantially worse.
- **`grep` here is `ugrep` 7.8.4** and silently reads nothing (exit 1) when its stdout is
  the file it is reading. Never append a summary to the log you are grepping.
- **`docs/MagicCompRules.txt` is gitignored and DIFFERS PER WORKTREE** (this worktree:
  md5 `89cb0227aa6a4e0b2510e3b4c4e45cb2`). Carry **rule number + quoted sentence, never a
  line coordinate.**
- **The oracle parser has MOVED** out of `crates/engine/src/parser/` into `phase-parser`.
  `CLAUDE.md`'s parser table and every pre-move citation are stale; parser gates need
  `-p phase-parser`.
- **Cargo discipline:**
  `CARGO_TARGET_DIR=/home/rajah/.cache/cargo-target-onstack-3a CARGO_INCREMENTAL=0 flock /tmp/claude-1000/cargo.lock nice -n 19 cargo …`,
  **each leg its own flock**. `cargo fmt` needs no lock. Never `cargo clean`, never
  `cargo-sweep`.
- **The cargo-lock row is the ORCHESTRATOR's** (claiming is a commit). It has now been
  over-held twice in this run — ~73h and ~62h — both times because a context boundary
  fell between a run finishing and the orchestrator's next look. **Release at the end of
  the RUN; a claim should carry an expiry a later reader may clear.**

---

## 11. Document identities — a citation names its document, its size and its hash

```text
phase-charter-revision-5          2550  46397b7bfe1fc5a2c9e1b49449aebe89  GOVERNING. §5=722-1266 (3-i), §6=1267-1387 (3-ii), §7=1388-1501 (3-iii)
phase-charter-round-13            3111  c675ebc4864513e4d1f2665c06765981  governing (base charter)
phase-charter-revision-1-round-3  1631  961b695d7c2dfaed2990370c2b59e043  governing on DIRECT disagreement with round 13
phase-charter-errata               683  fee8bd26e1ec121eec6c3cc208b21a84  9 entries, E1-E9
phase-3i-plan-revision-4          3097  24001106da6b70e5509625a7d56f4763  3-i's plan as executed
phase-charter-FROZEN              1519  3f38769f9c68ada8471fd88e44ebb2b2  ⚠ DECOY — do not open
phase-charter-round-5             1519  3f38769f9c68ada8471fd88e44ebb2b2  what FROZEN actually is
```

**Precedence is NOT "last wins":** round 13 → `revision-1-round-3` (only on direct
disagreement) → errata. `phase-charter-revision-1` and `-round-2` are **SUPERSEDED**.

**⚠ `phase-charter-FROZEN` is not the frozen charter.** It is byte-identical to
`phase-charter-**round**-5` — *round*, not *revision* — and rounds 9–13 **all** open
`# Phase Charter (round 8)`. **Identity = `wc -l` + md5 + the paired `-review-N` verdict
file, never a filename and never a header.**

**⚠ `### 4. Deferral list` is NOT a unique heading** — it occurs three times (`:1154`,
`:1330`, `:1442`), one per phase section. 3-ii's is the one inside §6 (`1267-1387`), i.e.
**`:1330`**. **Select it by enclosing section, never by grepping the heading text**: a
heading name is not an address, and auditing a diff against the wrong phase's allowlist
produces a false finding that looks entirely legitimate.

**A claim about WHY a text says what it says is a claim about its HISTORY** — settle it
by diffing the predecessor, never by reading the version in hand. And **a line that wraps
cannot be grepped as one string**: `grep 'adds no unit'` over revision 5 returns **0**;
the findable key is `other two already carry`. Markdown emphasis inside a phrase breaks
`grep -F` the same way.

---

## 12. 3-i's outcome, for the record

Candidate `45098773a828dbd00247bc57e7500c2d6bb845f2` (tree `a480af05`), parent
`ce36259618`, **13 files / 846+ / 226−**, T2 = **9** with **0 scope escapes and 9/9
production paths touched** — the scope prediction was exact, not merely within budget.
All seven verification legs green; the controller-classification census **14 arms / 14
passing**, cross-checked against an independently measured expected 14 with names
matching one-for-one. Step 6 returned **4 findings** (2 MED / 2 LOW), all confirmed, plus
a fifth found during adjudication; fix round 1 closed all five.

**Carry-forwards still open at run level:** A5 remains the one 3-i claim that never had a
build; E8's wasm32 label; `phase-server`'s double-gated literal; `ctor_census.py`'s
order-defective blanker; the stale `client/public/card-data.json`; and the
deliberately-stale anchor `engine.rs:8110`.

**CLOSED 2026-11-26:** whether `tactical_gate.rs`'s two callers are genuinely
`#[cfg(test)]`-only — **they are, as is `planner/mod.rs:3208`**; the charter's claim
holds, measured by module span with boundary controls (§2).

**Phase 3-i's outcome, updated:** fix round 1 is committed. Candidate 2 =
`e1c2259323093f278dcfe1fe578ea034f3aed82f`, tree `936c294503c32fc5f09026ff0266300fbdfee98c`,
13 files / 879+ / 228−, **one commit** in the `PHASE_BASE..CANDIDATE` interval. Step 5's
completion gate and Step 6's re-review are the remaining gates; the round-2 reviewer
manifest is `<run-root>/phase-3i-review-impl-inputs-round-2` and it carries the reviewed
plan's identity, which round 1's dispatch omitted.

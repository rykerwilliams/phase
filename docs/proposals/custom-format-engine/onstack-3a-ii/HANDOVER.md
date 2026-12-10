# HANDOVER — OnStack phase 3a-II, run `onstack-3a-ii`

**For:** the next agent (and its operator) picking this run up on a different machine.

**As of** candidate `09122599e0798d2578319797952ccdfb647aa67c`, written 2026-12-10.

Everything below is measured, not recalled. Where a figure is load-bearing, the command that
regenerates it is named. Where I am uncertain, I say so — do not promote a labelled uncertainty
to a fact.

---

## 1. The stop point, and the single next action

**Phase 3-i is accepted. Nothing is in flight.** No agent is running, no build is running, the
advisory cargo-lock row is `none`, the worktree is clean, and `HEAD` equals the accepted
candidate. This is a phase boundary, which is the only clean place to hand this run over — a
half-planned phase would have left you holding an artifact no reviewer had seen.

**The next action is to dispatch the phase 3-ii planner.** Per `/engine-implementer` Step 1:
spawn a `general-purpose` agent, instruct it to invoke `/engine-planner` in **phase-plan mode**,
and give it exactly these inputs:

| input | where |
|---|---|
| the charter | `charter-revision-5.md` (see §3 for precedence — it is **not** simply "the latest") |
| the phase's entry | charter revision 5 **§6**, lines `1267–1387` |
| its deferral allowlist | `### 4. Deferral list` at charter `:1330` — **select by enclosing section, the heading is not unique** (§4) |
| the errata | `charter-errata.md`, **E1–E9** |
| prior phases' accepted summaries | `git log -1 --format=%B 09122599e0` (3-i), and the two commits below it for phases 1–2. **Accepted summaries only — never the debates** (§5) |
| the carry-forward brief | `phase-3ii-planner-inputs.md` |

Phase 3-ii is the heaviest of the three sub-phases. It widens `StackEntry.controller` to
`Option<PlayerId>`, lands `StackEntry::combat_damage` as the only producer of `None`, retires the
surviving `controller_for_unwidened_instrument` bridge, carries the wire mirror into TypeScript,
and decides the CR 608.2h delegation question. It is the first phase in which a controllerless
object exists at all — so the first in which absence is observable in either language, and the
first where the `??` fail-open in `StackEntry.tsx` goes live in the one language no build polices.

**Two things its plan must not inherit:**

1. **T1 must be re-derived, not read off charter `:1252`.** Errata **E9** falsified that band's
   carry-forward warrant.
2. **Every charter coordinate naming a file 3-i touched is stale by construction.** Charter §6 was
   written before 3-i landed. Measured in the census file alone: the charter names two prose claims
   at `:858` and `:914`; the shipped occurrences are at `:825`, `:873`, `:929`, `:945`, `:950` —
   roughly **+15 drift**. Re-measure every coordinate before relying on it.

---

## 2. Git state

```text
upstream   https://github.com/phase-rs/phase.git      (push DISABLED)
origin     https://github.com/rykerwilliams/phase.git (the fork)
```

Two branches now exist on the fork. **Both were pushed over SSH** — the fork's token lacks
`workflow` scope, so HTTPS push of an upstream-based branch is rejected. Use
`git push git@github.com:rykerwilliams/phase.git …`.

| branch | tip | contents |
|---|---|---|
| `engine/onstack-phase-3a-ii` | `09122599e0` | the 29 accepted engine commits, PR-clean — **no process docs** |
| `docs/onstack-3a-ii-handover` | this commit | the same 29 commits, **plus** this directory |

Fetch the handover branch to get both at once. The engine branch is kept docs-free deliberately:
3.1 MB of process record does not belong in an upstream PR.

### Phase chain — measured, and one correction to the record

Each phase's accepted candidate is the next phase's base:

```text
run base            154167c1280b6f8e5dcbe8cc9c7153adec7c0294   <- see correction below
phase 1 accepted    c745810c1c268feefc2a6dc1cba72601face8939   (phase-fit Entry 200)
phase 2 accepted    ce36259618e94c4dd6854ae3c524b073585140cd   (Entry 233)
phase 3-i accepted  09122599e0798d2578319797952ccdfb647aa67c   (Entry 288)  <- 3-ii's PHASE_BASE_SHA
```

**⚠ The run `BASE_SHA` recorded in phase-fit Entry 1 is `f74b069c0`, and it does not exist.**
`git cat-file -t f74b069c0` → *"Not a valid object name"*, with **zero** reflog hits across all
refs. It was presumably rewritten early in the run and has since been collected. Run-level
acceptance criterion 2 — *"the phases actually tile the run"* — is checked with
`git rev-list <prior accepted>..<phase accepted>`, so it needs a base that resolves.

**The measurable chain root is `154167c128`**, the parent of the chain's first commit
(`85a8d7ee50`, *"docs(custom-format): Phase 3a-II measured blast radius and the D9
recommendation"*) and also the merge-base with `upstream/main`. **I measured the tiling and it
holds:**

```text
154167c128..c745810c1   24 commits   (phase 1)
c745810c1..ce36259618    4 commits   (phase 2)
ce36259618..09122599e0   1 commit    (phase 3-i)
                        ---
154167c128..09122599e0  29 commits   = 24 + 4 + 1, so the intervals tile exactly
```

**One classification call is left open deliberately, because it is not mine to make
retroactively:** `85a8d7ee50` is a *docs* commit sitting inside phase 1's interval. If it counts as
run-preparatory rather than phase-1 content, the base is `85a8d7ee50` and phase 1's interval is 23.
The tiling holds either way; decide it at run-level acceptance and record the choice. **Do not
"fix" Entry 1** — the record is append-only; correct it in a new entry.

**`PHASE_BASE_SHA` for phase 3-ii is `09122599e0`**, by the per-phase identity rule. Do not rebase
it (see §7).

3-i's accepted diff is 13 files, +927/−229, **one** commit in `ce36259618..09122599e0` — every fix
round was folded in by `--amend`, so superseded candidates (`7b36bc39`, `45098773`, `e1c22593`) are
**reflog-only and will not survive the transfer**. That is intentional and costs nothing; the
phase-fit record carries what each round changed.

**Worktree on the old machine:** `/home/rajah/git/phase/.claude/worktrees/onstack-3a`. On the new
machine, create a fresh worktree at `09122599e0` — but read §6 first, because one environment
difference silently changes test results.

---

## 3. Document manifest and charter precedence

All nine files were copied with `cp` and verified byte-identical with `cmp`. Verify transit
integrity with `md5sum *.md` against this table.

| file | lines | md5 | role |
|---|---|---|---|
| `charter-revision-5.md` | 2550 | `46397b7bfe1fc5a2c9e1b49449aebe89` | **the governing charter** |
| `charter-errata.md` | 683 | `fee8bd26e1ec121eec6c3cc208b21a84` | **E1–E9**, governing |
| `charter-round-13.md` | 3111 | `c675ebc4864513e4d1f2665c06765981` | precedence root |
| `charter-revision-1-round-3.md` | 1631 | `961b695d7c2dfaed2990370c2b59e043` | precedence, conditional |
| `phase-3ii-planner-inputs.md` | 397 | `1456856f5cdac686fd1b42fd27773771` | **next step's input** |
| `phase-4-planner-inputs.md` | 291 | `037728270293b6f17178e51b33e47943` | phase 4 carry-forward |
| `phase-3i-plan-revision-4.md` | 3097 | `24001106da6b70e5509625a7d56f4763` | the reviewed plan 3-i implemented |
| `phase-3i-review-impl-inputs-round-3.md` | 352 | `d37b50312052b46cfaf0cd1ccfc82a4f` | Step 6 manifest template + env traps |
| `phase-3-planner-inputs.md` | 627 | `012ef0ed12ef56f319fa4a8b07c381df` | the **undecomposed** phase-3 brief — ⚠ superseded, see below |
| `phase-2-planner-inputs.md` | 1397 | `09645f344bd52652b54e53383ce0fcda` | phase 2's brief, for reference |
| `phase-fit-record.md` | 35099 | `9122af6c6e2d1c4c68b0ad205ddbbaca` | **the append-only process record, Entries 1–290** |

**⚠ `phase-3-planner-inputs.md` is superseded and carries a stale authority claim — do not use it
as 3-ii's brief.** It was written for the *undecomposed* phase 3, before the T4 firing split it into
3-i / 3-ii / 3-iii, so its scope and sizing describe a phase that no longer exists. Its `:14-18`
states the governing errata set as *"E1, E2, E2a, E3, E4, E5, E6, E7"* — **stale on both E8 and
E9**, and E9 is the erratum that withdraws 3-ii's T1 carry-forward warrant. **3-ii's brief is
`phase-3ii-planner-inputs.md`.** This file is shipped because it was asked for and because its
traced analogues and measured blast radius remain useful; it is not authority. Shipped verbatim —
a superseded artifact is not edited to look current.

### Charter precedence is NOT "last wins"

```text
charter-round-13.md  ->  charter-revision-1-round-3.md  ->  charter-errata.md
   (the root)             (only on DIRECT disagreement)      (final word)
```

`phase-charter-revision-1` and `-round-2` are **SUPERSEDED** and deliberately did not travel.

### Errata facts that are easy to get wrong

- **The governing errata set is whatever `grep -nE '^#+ E[0-9]' charter-errata.md` returns** — today
  E1 through E9 **plus `E2a`**, which is a `###` sub-entry inside E2 (`:116`) and is cited as
  authority both by `phase-3-planner-inputs` and by engine code (*"`E0451` at privatization per
  E2a"*). **Use `^#+`, not `^##`** — the narrower pattern silently drops lettered sub-entries, and
  an errata enumeration that misses an entry is the one axis where being wrong is unrecoverable.
  The charter's hard-coded "E1–E8" at `:52`, `:171` and `:1890` **predates E9**.
- **The user-authorized errata are E6, E7 and E8** — and only those. Find them with
  `grep -n 'Authorized by the [u]ser' charter-errata.md` (lines 275, 347, 430). E1–E5 and E9 are
  **not** user-authorized.
- **Charter revision 5 `:53` says "E6 and E8", dropping E7. That is an uncorrected charter defect,
  not a withdrawal.** A user authorization cannot be reversed on an agent's own read.
- **The `[u]` bracket in that grep is a self-match guard, not a typo. Do not "fix" it.**
- Any further charter or errata revision **must be surfaced to the user** before it is written.

---

## 4. Traps inside these documents

Four of these cost real time in this run. Each is a case of a document's *identity* being taken
from its filename instead of from measurement.

1. **`phase-charter-FROZEN` is NOT the frozen charter.** It is 1519 lines, md5
   `3f38769f9c68ada8471fd88e44ebb2b2`, byte-identical to `phase-charter-round-5`. It deliberately
   **did not travel**, so you cannot be misled by it here — but if you ever see a copy, remember:
   **document identity is `wc -l` + `md5sum`, never a filename or a header.**
2. **`phase-3i-plan` (1548 lines) is the round-1 unreviewed draft, not the plan that shipped.** The
   reviewed plan is `phase-3i-plan-revision-4.md` (3097 lines). A fix agent in this run "corrected"
   my plan coordinates from the draft and was wrong; had I accepted the correction I would have
   handed the next reviewer the draft's line numbers. The draft deliberately did not travel.
3. **`### 4. Deferral list` is not unique** — it occurs at charter `:1154` (§5, phase 3-i), `:1330`
   (§6, phase 3-ii) and `:1442` (§7, phase 3-iii). **Select by enclosing section.**
4. **A wrapped comment line cannot be grepped as one string.** Several "this text does not exist"
   conclusions in this run were instrument artifacts of exactly this.

---

## 5. What did not travel, and why

The run record on the old machine is **18 MB**; this directory is **3.1 MB**. The ~13 MB left
behind is the round-by-round *debate*: `phase-1-plan-round-2` … `-round-15` (400–575 KB each), the
per-round review outputs, the phase matrices, the charter review rounds, and the superseded charter
revisions.

**This is a deliberate exclusion, not a size concession.** `/engine-implementer` specifies that
phase planners receive "prior phases' accepted summaries (**never their debates**)". The accepted
summaries are the commit messages, which travel in git. Everything a future phase actually consumes
is in §3.

If you ever genuinely need a debate artifact, it is at
`<git-common-dir>/engine-implementer-runs/onstack-3a-ii/` on the original machine. Nothing in the
remaining pipeline reads from it.

**Note on continuing the record:** the phase-fit record here is a *copy*, current through **Entry
290** (which records this handover, the two findings in §2 and §10, and the suspension state). If
you resume on the new machine, re-establish the live record at
`<git-common-dir>/engine-implementer-runs/onstack-3a-ii/phase-fit` (seed it from
`phase-fit-record.md`) and append there. Keep this committed copy as the handover snapshot, or
refresh it at the next phase boundary — but **do not maintain two live records**, and note that the
skill's provenance contract forbids SHA-bearing acceptance ledgers.

---

## 6. Environment — what the new machine must re-establish

These are not preferences. Four of them change what a test run *reports*.

1. **`docs/MagicCompRules.txt` is gitignored and differs per worktree.** This worktree's copy is
   977,752 bytes, md5 `89cb0227aa6a4e0b2510e3b4c4e45cb2`. Run `./scripts/fetch-comp-rules.sh` on
   the new machine. **Carry a CR rule number plus its quoted sentence, never a line coordinate** —
   coordinates do not travel between copies, and two agents can verify against different rules text.
   Every CR number must be grep-verified in the worktree before it is written.
2. **`client/public/card-data.json` is gitignored and stale on the old machine** (99,344,875 bytes,
   dated Oct 1). It causes **exactly 2** `phase-engine` test failures, and those 2 are *expected* —
   match failures **by kind, never by count**. **Do not regenerate it; that is an open user
   decision.** The sharp edge: **a fresh worktree turns those 2 failures into 2 silent passes.**
   That is why Steps 4 and 5 measured in the implementation worktree, a **declared deviation** from
   the skill's *"Run the checks in a clean worktree at `CANDIDATE_SHA`, not in the implementation
   worktree"*. On the new machine, establish which of the two states you are in **before** reading
   any engine test result.
3. **Tilt was NOT running on the old machine** — `tilt get uiresource clippy` exits **127**, and it
   should not be installed there. CLAUDE.md's "Tilt is always running" does not hold; verification
   went through direct cargo behind the advisory lock. **Re-check on the new machine**; if Tilt is
   up, prefer it as CLAUDE.md says.
4. **`cargo-nextest` is not installed** (`cargo nextest` → "no such command").
5. **`cargo … --workspace` cannot build at any commit in this run**: `crates/feed-scraper` →
   `reqwest` → `native-tls` → `openssl-sys v0.9.116`, with no `libssl-dev` present. It exits **101
   with zero rustc diagnostics**. **That is a cannot-answer, never a red.** Use
   `--workspace --exclude feed-scraper`, or install `libssl-dev` on the new machine.

### Instrument traps (each one produced a wrong conclusion in this run)

- **`cargo test -p phase-engine` fail-fasts after `--lib`.** `--no-fail-fast` is mandatory.
- **A test-name filter matching nothing exits 0.** Always pair with a positive control.
- **`cargo … | tail` reports `tail`'s exit code.** Use `PIPESTATUS`.
- **`--all-targets` is mandatory for clippy**, or inline `#[cfg(test)]` modules are never linted.
- **`^error(\[E[0-9]+\])?:` is over-broad** — it matches cargo's own `error: test failed, to rerun
  pass …` summaries. True rustc diagnostics are `^error\[E[0-9]+\]:`.
- **A sub-second cargo leg with no `Checking`/`Compiling` lines reported the CACHE, not your
  change.** `EXIT=0` is identical either way. Read wall time and unit lines, not the exit code. The
  proof that `--all-targets` reached every target is the **fingerprint files**
  (`test-lib-*.json`, `test-integration-test-*.json` under `$CARGO_TARGET_DIR/debug/.fingerprint`) —
  `Checking` lines are per-*package*, not per-target.
- **`grep` on the old machine is ugrep 7.8.4**, not GNU grep.
- **Integration tests are sharded** into `integration`, `integration_2`, `integration_3`, …
  `--test integration <name>` reports `0 tests … N filtered out`, which reads like "not compiled"
  and is not.
- **One census figure is both pattern- and load-dependent.** `^test <census>::` unanchored returns
  **15**; anchored `\.\.\. ok$` returns **14**; dedupe-by-name **14**; control `grep -c '#\[test\]'`
  **14**. The 15th line is `test no_tag_is_an_orphan has been running for over 60 seconds`, which
  fires in **full-suite** runs (~1977–2004 s) and **not** in a filtered run (~46–48 s). This figure
  was mis-scoped three times in this run — state **both** conditions whenever you quote it.

### Cargo discipline on the old machine

Tilt absent, so builds ran directly, serialized behind an advisory lock. The row is in
`WORKLIST.md` on the fork's `main`. **Claim it before any compiling cargo command; release it when
the run ends; write timestamps from `date -u`, never by hand.**

```text
CARGO_TARGET_DIR=/home/rajah/.cache/cargo-target-onstack-3a CARGO_INCREMENTAL=0 \
  flock /tmp/claude-1000/cargo.lock nice -n 19 cargo <leg>
```

**Each leg gets its own `flock`** — never one `flock` wrapped around a whole pass. `cargo fmt` needs
no lock. That warm target dir is **215 GB**; the box was at 83 % (302 G free). **Never `cargo clean`
and never `cargo-sweep`** — other agents' artifacts live there.

Two symmetrical failures to avoid, both from asserting the row's content from *intent* rather than
*measurement*: I **over-held** it (releasing late) and separately **under-held** it (~30 minutes,
after releasing on a prediction that a review agent "mostly reads" — it compiled). Sweep
`/proc/*/exe` after a delegate starts, and re-claim rather than quietly re-releasing, so the row's
history stays honest. **The row must describe what is true of the box right now.**

---

## 7. Upstream drift — measured, with a recommendation

Measured 2026-12-10 after fetching `upstream`:

```text
engine/onstack-phase-3a-ii  vs  upstream/main        29 ahead, 784 behind
merge-base                                           154167c128  (2026-11-04)
upstream commits touching crates/engine/src/types/game_state.rs   187
                          client/src/adapter/types.ts              90
                          crates/engine/src/game/stack.rs          57
                          crates/engine/src/game/derived_views.rs  51
```

That looks alarming, so I measured the question that decides whether it matters:

```text
StackEntry struct declaration, md5 of the block:
  merge-base 154167c128   e8d9d6ae26cf3bcb222a01e125a4a746
  upstream/main           e8d9d6ae26cf3bcb222a01e125a4a746   <- byte-identical
```

**Upstream has not touched `StackEntry` in 784 commits.** The pickaxe for its declaration returns
nothing, and upstream's copy still reads `pub controller: PlayerId` with the same four fields. So
the 187 `game_state.rs` commits are churn elsewhere in a 40k-line file: **the collision surface is
textual, at rebase time — not semantic, at planning time.** `PROTOCOL_VERSION` is likewise safe; it
is generated from the package major version, not a hand-edited constant, so phase 4's deferred bump
has nothing to collide with.

**Recommendation: do not rebase mid-run.** A rebase rewrites the accepted candidates, which forks
the chain that both the per-phase identity rule and the run-level chain-integrity check are built
on, and it buys nothing semantic. The drift is a one-time handoff cost that grows at roughly
**45 commits/day**. If the operator prefers to pay it earlier, treat it as a deliberate step with
its own verification — never as something folded into a phase.

---

## 8. What remains in the run

```text
phase 3-ii    charter §6,  :1267–1387    <- NEXT
phase 3-iii   charter §7,  :1388–1501
phase 4       charter §11, :1709
run-level integration review
```

**Run-level acceptance requires all three of:** every phase accepted on its own review and checks;
the phases actually tiling the run per `git rev-list`; and `/review-impl` in **integration mode**
over `BASE_SHA..final CANDIDATE_SHA` returning **zero** findings. Bound: at most one fix phase per
integration round; findings still present after two fix phases → **stop and surface to the user**.

Only run-level acceptance emits a Final Report or a PR handoff. Per-phase acceptance emits
**neither** (`SKILL.md:194`) — which is why nothing has been PR'd yet.

### Open run-level carry-forwards

- **A5** — the one 3-i claim that never had a build.
- **E8's wasm32 label**, and `phase-server`'s double-gated literal.
- **`ctor_census.py`'s order-defective blanker.**
- The stale `client/public/card-data.json` (§6.2) — an open user decision.
- The **deliberately** stale anchor at `engine.rs:8110`.
- The **dead `"stack_entry"` whitelist arm** in the census: `"stack_entry".rsplit('_').next()` is
  `"entry"`, so the arm is unreachable. Known, disclosed, deliberately left untouched.
- **Plan §1.2's base-stamped fence-read figure**: "the fence's only widened-member read — exactly
  one line" now reads **three** at the candidate, all in the new test and **none in production**.
  A snapshot-vs-rule defect in the plan rather than the code.
- **CR 405.2 is the tighter cite than CR 405.1** for stack ordering. Pre-existing annotation,
  unchanged, correctly not charged to 3-i.

---

## 9. Pipeline conventions this run established

Not all of these are in `SKILL.md`; all of them were paid for.

- **The orchestrator owns the commit. The executor never commits, stages, pushes or stashes.**
  Stage by explicit pathspec — **never `git add -A`**.
- **Reviewers get withheld inputs.** Each `/review-impl` round ran a fresh `general-purpose` opus
  agent with: no adjudication narrative, no executor completeness claims, no statement that any leg
  passed, and every manifest figure explicitly flagged as contradictable. Phase 3-i converged
  **4+1 → 2 LOW → 0** across three independent reviewers under that discipline. A single clean
  round proves little; three reviewers converging downward on withheld inputs is the actual
  argument.
- **Step 6 requires four inputs** — *"with the original task, the reviewed plan, the in-scope paths,
  and any prior findings"* (§10 explains which skill version that quote is from). Round 1 of 3-i
  omitted the reviewed plan. The manifest template that fixes this is
  `phase-3i-review-impl-inputs-round-3.md`.
- **LOW findings do not count toward T4, but they do count against "clean".**
- **Never retype a subagent's artifact.** Persist by `cp`/extraction and verify with `cmp` or
  printed control strings. Run-directory artifacts are untracked, so edit-in-place is irreversible —
  give per-round files per-round names.
- **A falsified snapshot is repaired by reformulating it, not by refreshing it.** Prefer a symbol
  name over a line number, "every case in §Y" over "the four cases". Where only the figure carries
  the information, name the command that regenerates it. Four of 3-i's five round-1 findings were
  this one defect in different places.
- **Never revert, overwrite or undo work you did not do** — several agents share this repo. Never
  `git stash` for any reason; the stash stack is shared across worktrees. Never `git checkout` /
  `restore` / `reset` a file you did not modify. Never `Write` over a whole file where an `Edit`
  would do.
- **Do not touch PRs #8896, #8899, #8911, #8901 or their worktrees** — standing user instruction;
  that is phase-42 agents' work.
- **A permission denial is never laundered.** A subagent or peer cannot grant an escalation; refuse
  and surface to the user.
- **Adjudication-by-measurement is in-bounds for the orchestrator; authoring content is not.** On
  four occasions a subagent refuted a premise I had briefed it with and was right; on two others I
  corrected a reviewer's supporting claim while its finding still stood. **A finding and its
  prescribed fix are separate claims** — relaying a prescription does not upgrade it.

---

## 9a. Answers to the three questions from the new machine

### A. The `603.7d–g` erratum — **already decided, as `d-f`. Nothing to decide, and nothing to sweep.**

**Do not change these citations.** Errata **E1** settled this, its `Status` line reads *"correction
below is authoritative"*, and phase 1 round 11 (`f90446ddd`) already swept **all 33** code sites
from `603.7d-g` to `603.7d-f`. I verified the sweep is complete: `grep -rc 'CR 603.7d-g' crates/`
returns nothing.

The governing spelling is **`CR 603.7d-f`**, because that is what **CR 113.8's own closing sentence
cross-references**: *"To determine the controller of a delayed triggered ability, see rules
603.7d–f."* Measured independently in this worktree's rules copy (md5 `89cb0227…`):

```text
every 603.7 range the rules text spells:   603.7d–f   x6
occurrences of 603.7d-g in the rules:      0
```

**I derived `d–g` myself before reading E1, and I was wrong in the way E1 predicted.** The facts
behind that derivation are true — `603.7a` through `603.7h` all exist, and `603.7d`, `e`, `f` **and
`g`** each assign both the source *and* the controller of a delayed triggered ability (d = spell,
e = activated/triggered ability, f = static ability generating a replacement effect, g = static
ability allowing an action), while `603.7h` is about once-per-turn creation timing and assigns
neither. So `d-f` really does omit an on-topic subrule. E1 names that trade explicitly and rules on
it: *"That omission is **WotC's own in their cross-reference**, not an engine error … **Cite what
the rules cite.**"* Acting on my derivation would have reversed a completed, authorized correction
across ~20 sites. **An erratum marked authoritative is read before the rule is re-derived, not
after.**

One instrument note, because it nearly produced the opposite error: `grep -nE '^603\.7[a-z]?\.'`
matches **none** of the subrules — they carry **no trailing period** after the letter
(`603.7a Delayed triggered abilities…`). A zero from that pattern is an instrument failure, not an
absent rule.

**The only genuinely open remnant** is the one E1 declares outstanding on purpose: five
*pre-existing* citations of the same class, outside phase 1's scope and still present —
`CR 603.7a-c` ×4 (`fathom_seer_morph.rs:2715`, `:2941`, `:3282`;
`oracle_ir/snapshot_tests.rs:1267`) and `CR 603.7a-b` ×1 (`oracle.rs:6996`). They are **not**
3-ii's business; E1 says so. If they are ever fixed, it is a standalone comment-only commit, not a
passenger on a phase.

### B. Should 3-ii reject saved stack entries with no `controller` key? — **No.**

Three measured reasons, and one thing 3-ii must do *instead*.

1. **The charter already pins admission for `StackEntry`, and asserts it.** §6's **V-C2 /
   V-C2-TEST** row: *"the key became optional, **and the type change did it, not an attribute**;
   remove the `controller` key and assert `by_default_controller() == None`, with the key-present
   positive **first**. Modelled on `extra_phase_identity_defaults_when_absent`."* A rejection would
   make 3-ii's own chartered verification row fail by construction.
2. **Rejection belongs to phase 4, at a different layer.** §6's deferral list sends *"D-FENCE-ADMIT's
   enforcing restore-admission gate"* and *"the replay and restore admission gates"* to phase 4, and
   round 13's phase-4 restore row is written for exactly this shape: *"a raw serialized payload with
   the controller key deleted … refused by **the chokepoint's own refusal and not by the
   deserializer**."* Rejecting in serde would implement phase 4's gate in the one place the charter
   says it must not live.
3. **§11 item 3 makes V-C2 the thing that *arms* phase 4's row:** *"Phase 4's restore row has no
   subject if phase 3's claim 2 measures that the key stayed required. That measurement lands in
   3-ii."* So admitting the key is what gives phase 4 a subject. (I nearly filed the opposite
   direction of the iff — a non-combat-damage entry decoding controllerless — as an unattributed
   gap. It is attributed, right here.)

**And the fact 3-ii needs that was open until now: 3-i chose (γ) for the fence.** Plan revision 4
§4.1 — *"**D-FENCE-ADMIT — DECIDED: the charter's (γ), AS DEFINED.** `Option<PlayerId>` + a
field-level `#[serde(deserialize_with = …)]` with no `default`: **a missing key is refused; `null`
decodes to `None`.**"* Confirmed in the landed code:

```text
#[serde(deserialize_with = "deserialize_fence_controller")]
pub controller: Option<PlayerId>,
```

with a rustdoc that forbids the alternatives in terms: *"Add NO `#[serde(default)]` here or on the
container, and NO `skip_serializing_if`: either one silently re-admits the omitted key or stops
emitting the `null` that discriminates the legitimate controllerless capture from a forgery."*
CMD-FENCE-OPT now reads **1 of 7** (it was 0 of 7 at the base) — the fence has acquired its first
`Option` field, and it is this one.

**So the two structs take deliberately opposite admissions, and that is chartered, not an
inconsistency:** §11 item 5 — *"The fence's absence shape is **different in kind** and revision 5
says so: 3-i decides the shape, phase 4 owns the ENFORCING gate … phase 4 may not treat the shape as
open and may not treat the gate as closed."* `StackEntry` is the live game object, where tolerating
omission is this repo's convention; the fence is an identity proof, which must distinguish a
legitimate controllerless capture (`null`) from a forgery (key absent).

**What 3-ii must do instead of rejecting:**

- **V-RT3 leg (b) is now determined, not open.** It asserts against **γ**: a forged payload
  *omitting* `controller` is refused for the fence, while a legitimately captured controllerless
  fence emits `null` and round-trips. §6 wrote this as *"whichever branch 3-i chose"* — it is γ.
- **Record the asymmetry on the `StackEntry` side.** The fence's rustdoc already forbids adding
  `default`; `StackEntry` needs the converse note — that omission is admitted here *deliberately*,
  with the reason and with phase 4's gate named — so that no later reader "harmonizes" the two
  fields and silently closes phase 4's subject.
- **Do not add `#[serde(default)]` to make V-C2 pass.** V-C2's own wording is the trap-closer: the
  key must become optional **because the type changed**, not because an attribute was added. An
  attribute would make the test pass while falsifying what it claims to measure.

### C. Node 24 / pnpm / client packages / wasm-bindgen-cli — **yes, install them.**

**3-ii is the first phase in this run whose verification cannot be done by reading.** Its scope
includes three TypeScript files and a React test directory, and two chartered rows need a working
frontend toolchain: **V-MIRROR-ii** requires that `cardFlightSpecs.ts` *compiles* (the wire mirror
forces exactly one `tsc` error, derivable from three declarations but not *provable* without a
build), and **V-R2F** requires React tests asserting the badge is absent and the seat colour
neutral, with a paired positive, plus two existing fallback-chain tests staying green. The charter
itself flags why this matters more here than usual: the `??` fail-open in `StackEntry.tsx` goes live
in *"the one language where no build can catch it."*

**Versions — match the repo, don't take the newest:**

| | install | why |
|---|---|---|
| Node | **24** | CI pins `node-version: 24` in five workflow jobs. The old machine ran **v20.19.5**, which is *behind* CI — so 24 is both the ask and the correction. |
| pnpm | **9.15.9 exactly** | `client/package.json` sets `"packageManager": "pnpm@9.15.9"`. A generic `npm i -g pnpm` lands pnpm 10 and fights the pin; let **corepack** honour it. |
| client packages | yes, `pnpm install` in **`client/`** | there is **no root `package.json`** — the workspace root for the frontend is `client/`. |
| `wasm-bindgen-cli` | optional for 3-ii | the old machine has **0.2.121**; if installed, match that, since the CLI must match the crate version. 3-ii's scope touches no wasm path. |

**One measurement that saves a scare:** `crates/engine-wasm/src/lib.rs:4066` calls
`StackEntry::new(`, which looks like 3-ii blast radius. It is not. `StackEntry::new` currently takes
a **total** `controller: PlayerId`, and 3-ii changes only its *body* (wrapping in `Some`), not its
signature — so every existing caller compiles unchanged and `engine-wasm` stays out of scope. The
charter's omission of it from §6's scope hints is **correct**, not an oversight.

---

## 10. ⚠ READ THIS BEFORE RESUMING — two different `engine-implementer` skills exist

**The pipeline spec is not the same in both checkouts of this repo, and the difference changes the
acceptance bar.** I found this while verifying my own citations in §9, and it is the single most
consequential thing in this handover.

| | lines | md5 | where |
|---|---|---|---|
| **version A** — what this run used | 231 (one file) | `b915b5c61d2c4ecc9e8db0a291a9b3c5` | `/home/rajah/git/phase/.claude/skills/engine-implementer/SKILL.md` (main checkout) |
| **version B** — on this branch | 294 + 4 companions, 709 total | `e893ee1082757f6b1ff9cc678193eb64` | `<worktree>/.claude/skills/engine-implementer/` — `SKILL.md`, `chartered.md`, `executor.md`, `pr-handoff.md`, `scout.md` |

Phases 1, 2 and 3-i all ran under **version A**, because this session's cwd was the main checkout
when the skill loaded. **A fresh agent whose cwd is the worktree will load version B** — a different
spec — and will not notice unless told.

Measured differences that matter:

- **`T4` does not exist in version B.** Zero occurrences across all five files; 23 in version A.
  T4 is the retroactive non-convergence trigger, and **T4 is what decomposed phase 3 into
  3-i / 3-ii / 3-iii in the first place.** The charter is frozen and still governs, so nothing is
  invalidated — but a reader of version B will find charter references to a trigger their skill
  never mentions.
- **The acceptance bar is looser in version B.** Version A: *"the review returns **no findings**"*.
  Version B: *"the review returns no `behavior` finding and its `text` findings are applied … or
  only residuals the run limits allow, listed"* — a severity-typed bar, plus a new "small-change
  lane" for the plan loop.
- T1 (≥2 units), T2 (≥13 scope paths) and T3 are present in **both**, with identical thresholds.
  `PHASE_BASE_SHA`, the phase-fit record and integration mode survive into version B's
  `chartered.md`.

**Recommendation: hold the remaining phases to version A's bar — zero findings of any kind.** Phases
1, 2 and 3-i each cleared it (3-i's round 3 returned literally zero), so adopting version B's looser
bar mid-run would mean 3-ii, 3-iii and phase 4 land on a weaker guarantee than the phases beneath
them, inside one PR. If the operator prefers version B's typed bar, that is a legitimate choice —
but it is a **conscious, surfaced decision about run consistency**, not a detail to inherit silently
from whichever directory the agent happened to start in.

Either way: **state in the phase-fit record which version each remaining phase ran under.** And
note the general lesson, which this run paid for repeatedly and which I just re-paid writing §9 —
**a line coordinate is not an identity.** Cite a requirement by its quoted sentence plus the file's
`wc -l` + `md5sum`, never by line number alone.

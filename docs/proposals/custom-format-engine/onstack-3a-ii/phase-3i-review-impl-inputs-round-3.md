PHASE 3-i — /review-impl PHASE MODE, ROUND 3 — REVIEWER INPUT MANIFEST
run-id onstack-3a-ii
================================================================================

§0. WHY THIS FILE LIVES HERE

Round 1's manifest was written to the session scratchpad and was WIPED. The
scratchpad is session-scoped; `<git-common-dir>/engine-implementer-runs/<run-id>/`
survives. Every input a later step needs belongs here. This file is the complete
set of spawn inputs for the round-3 reviewer and nothing in it depends on a
scratchpad path.

`SKILL.md:190` requires the Step 6 reviewer receive FOUR things: the original
task, THE REVIEWED PLAN, the in-scope paths, and ANY PRIOR FINDINGS. Round 1's
dispatch omitted the reviewed plan — a real defect, not a judgement call, and
notable because round 1's strongest finding (F1 below) was one that could only
be attributed by someone holding the plan. Phase mode adds the charter, the
phase index, and the deferral allowlist.

--------------------------------------------------------------------------------
§1. THE ORIGINAL TASK

Phase 3a-II of `docs/proposals/custom-format-engine/COMBAT_DAMAGE_ON_STACK.md`:
"Controller privatization". Phase 3 fired the phase-fit gate and was decomposed
by charter revision into 3-i / 3-ii / 3-iii.

Phase 3-i's chartered goal, verbatim from the charter's §5 heading: **"Represent
absence at every destination"**. Every representation destination that consumes
the by-default controller must express absence, sourced from the already-`Option`
accessor `StackEntry::by_default_controller()`. `StackEntry.controller` itself is
NOT widened in this phase — that is 3-ii's. No behaviour change is intended and
no serialized byte is intended to move on the encode side.

--------------------------------------------------------------------------------
§2. THE REVIEWED PLAN  (REQUIRED INPUT — read it from disk, do not infer it)

    path  <run-root>/phase-3i-plan-revision-4
    lines 3097
    md5   24001106da6b70e5509625a7d56f4763

**IDENTIFY IT BY `wc -l` + md5, NEVER BY FILENAME.** This matters concretely in
this run. A 1548-line file named `phase-3i-plan` also exists in the run
directory: it is the ROUND-1 UNREVIEWED DRAFT. A copy of that draft was what sat
in the scratchpad, and the fix-round agent measured plan coordinates against it
in good faith and reported that the brief's coordinates "do not resolve". They
resolve exactly in revision-4. Verify any coordinate you are given against the
md5 above before concluding it is wrong.

Row coordinates in revision-4, printed by `grep -n` (the tool that owns them):

    :321   CMD-OPT  — the three serde-population counts
    :938   the `scenario.rs` audit cell
    :939   the `render/game.rs` audit cell  (relevant to F1)
    :2054  V-SERDE-SHAPE
    :2059  V-RC

--------------------------------------------------------------------------------
§3. CHARTER, PHASE INDEX, DEFERRAL ALLOWLIST

    charter      <run-root>/phase-charter-revision-5
                 2550 lines, md5 46397b7bfe1fc5a2c9e1b49449aebe89
    phase index  3-i
    phase entry  §5, charter lines 722-1266
    allowlist    `### 4. Deferral list` at charter line **1154**

**THE DEFERRAL-LIST HEADING IS NOT UNIQUE.** `### 4. Deferral list` occurs three
times — :1154 (§5 / 3-i), :1330 (§6 / 3-ii), :1442 (§7 / 3-iii). Select it by
ENCLOSING SECTION, never by grepping the heading text.

**CHARTER PRECEDENCE IS NOT "LAST WINS":** `phase-charter-round-13` →
`phase-charter-revision-1-round-3` (only on direct disagreement) → the errata.
`phase-charter-revision-1` and `-round-2` are SUPERSEDED.

**ERRATA ARE PART OF THE GOVERNING TEXT.** `<run-root>/phase-charter-errata`,
entries **E1 through E9**; the governing set is whatever
`grep -nE '^## E[0-9]' phase-charter-errata` returns, NOT the charter's
hard-coded "E1-E8" at `:52`/`:171`/`:1890`, which predates E9 and cannot speak to
it. Three errata carry explicit user authorization — **E6, E7, E8**
(`grep -n 'Authorized by the user'`). E1-E5 and E9 do NOT. Charter revision 5
`:53` says "E6 and E8", dropping E7; that is an uncorrected defect in the
charter, not a withdrawal.

**E9 bears directly on this phase:** it records that the charter's "D-FENCE-ADMIT
adds no unit" clause (§5) is FALSIFIED by measurement, and that 3-i's T1 band at
charter `:1252` loses its carry-forward warrant with it. A reviewer checking the
Sizing consistency must re-derive T1 rather than read it off the charter.

**`phase-charter-FROZEN` IS NOT THE FROZEN CHARTER.** It is 1519 lines, md5
`3f38769f9c68ada8471fd88e44ebb2b2`, byte-identical to `phase-charter-round-5` —
an intermediate round, not revision 5. Filename and header are not identity.

--------------------------------------------------------------------------------
§4. THE REVIEW SPAN AND THE FROZEN SCOPE

    PHASE_BASE_SHA  ce36259618e94c4dd6854ae3c524b073585140cd
    CANDIDATE_SHA   09122599e0798d2578319797952ccdfb647aa67c
    tree            ab135f94a7308cbe5d2b044411b85ac0ef297d4e
    branch          engine/onstack-phase-3a-ii
    worktree        /home/rajah/git/phase/.claude/worktrees/onstack-3a
    diff            13 files, 927 insertions(+), 229 deletions(-)
    interval        `git rev-list PHASE_BASE..CANDIDATE` = ONE commit

(Round 2 reviewed `e1c2259323`; fix round 2 is folded in by amend, so that SHA is
reflog-only and is NOT your span. Reproduce the figures above yourself.)

The nine frozen PRODUCTION paths (plan §6.2):

    crates/engine/src/types/game_state.rs
    crates/engine/src/game/derived_views.rs
    crates/engine/src/game/scenario.rs
    crates/engine/src/game/stack.rs
    crates/engine/src/types/resolved_commands.rs
    crates/manabrew-compat/src/lib.rs
    crates/phase-llm/src/render/game.rs
    crates/phase-llm/src/game_decision.rs
    client/src/adapter/types.ts

Plus four files under `crates/engine/tests/integration/`, which the phase-fit
counting rule excludes from T2 outright:

    cr733_resolved_stack_push.rs
    deterministic_game_state_serde.rs
    spell_controller_is_derived.rs
    stack_entry_controller_classification_census.rs

T2 = 9, margin 4 to the gate's 13. Nothing outside these 13 was touched.

--------------------------------------------------------------------------------
§5. PRIOR FINDINGS  (REQUIRED INPUT)

Round 1 of `/review-impl` returned FOUR findings; a fifth was found while
adjudicating them. All five were confirmed against the tree before being acted
on, and all five were fixed in fix round 1, which is folded into
`CANDIDATE_SHA`. They are listed so you do not spend the round rediscovering
them — and so you can check whether each FIX is right, which is a different
question from whether the finding was.

F1 [MED] `crates/phase-llm/src/render/game.rs`
    The absent arm rendered `(controlled by no controller)`: the `match`
    returned only the seat slot while the wrapper supplied `(controlled by {})`.
    FIX: the bound variable now holds the WHOLE parenthetical, so the absent arm
    renders `(no controller)`, mirroring the sibling in `game/scenario.rs` which
    already replaces its whole parenthetical. The present arm's rendered bytes
    are unchanged and pinned by `out.contains("(controlled by Player 1)")`.
    The plan's audit cell for this destination (revision-4 `:939`) said
    "audited surrounding prose = **none**", which was wrong — `(controlled by
    {})` is surrounding prose of exactly the audited kind.

F2 [MED] `crates/engine/tests/integration/cr733_resolved_stack_push.rs`
    V-RC (plan `:2059`) requires the diagnostic's RENDERED text be pinned,
    because `{0:?}` on the widened payload is what an operator reads. Only the
    variant-level `matches!` had been repaired.
    FIX: `assert_eq!` on the rendered string added beside the existing
    `matches!` in the same test, at `:264`. The pin was DERIVED BY RUNNING the
    code behind a deliberate `@@UNDERIVED@@` sentinel (so the test had to fail
    first) and taken from the printed `left:` — not predicted from `Debug`.
    Zero sentinel residue remains. The pin is deliberately coupled to
    `PlayerId`'s `Debug`; that coupling is the contract `{0:?}` states.

F3 [LOW] `crates/manabrew-compat/src/lib.rs`  (two defects, one block)
    (a) A loop asserted that the absent-controller CONSTANT's string value does
    not contain `".unwrap_or("` and two siblings. A `&str` VALUE can never carry
    a Rust method-call spelling, so the assertion held for every possible value
    including every value it was meant to reject — vacuous.
    FIX: deleted, with the comment now naming the instrument that DOES police
    the claim (the census's `forbidden_totaling` arm, whose walked roots include
    `manabrew-compat/src`) rather than keeping a second file-scoped copy of that
    sweep. NOTE the consequence, which is worth your eye: this removed the only
    artifact in that crate that LOOKED like a hostile for the claim, leaving
    prose plus a cross-crate citation.
    (b) The same block said the adjacent `.unwrap_or_default()` sat "three lines
    below" the encode. Measured: 18 lines below.
    FIX: restated over the mechanism with no distance stated at all.

F4 [LOW] `crates/engine/src/game/derived_views.rs`
    Rustdoc justified `default` by "consistency with the struct's five sibling
    plain `Option<T>` fields". **The count is TRUE.** The defect is that it is a
    transcribed cardinality (falsified by the next field added) AND that it
    names a narrower population than the convention it claims consistency with:
    CMD-OPT (plan `:321`) rests on the `Option`-BEARING fields, 6 of 6 at the
    base, of which `printing` is nested rather than plain.
    FIX: restated over the mechanism — every `Option`-bearing field here pairs
    `default` with a `skip_serializing_if`, plain or nested — with no
    cardinality and no member list. No assertion added (the plan forbids one).

F5  Round 1's reviewer cited charter `:1065` for V-RC and plan `:2059` for it.
    The plan citation is correct. The charter `:1065` citation is NOT — that
    line is a V-R2F row (the frontend behavioural leg, `DEFERRED(phase 3-ii)`).
    The miscitation does not dissolve F2; it was chased and found to rest on a
    wrong line.

ROUND 2 returned no HIGH, no MED, TWO LOW and rediscovered none of F1-F5. It
independently verified all five fixes as correct. Both LOWs were confirmed by
measurement and fixed in fix round 2, which is folded into this candidate:

L1  `crates/engine/tests/integration/stack_entry_controller_classification_census.rs`
    The module doc enumerated the declaring file's `.controller` receiver hits
    as a roster with multiplicities ("`ability` ×4 … and six singletons (…)")
    and concluded "Every non-`self` receiver is a different type".
    FIX: reformulated — NOT refreshed — as the rule the precision claim needs
    (no non-`self` receiver is a `StackEntry` receiver and none carries a
    whitelisted receiver name, so the key admits exactly the `self` hits, which
    are exactly the `EXEMPT_DEFINING_MODULE` bodies). No roster, no
    multiplicity, no total, no cardinality anywhere in the new text. Changing
    "six" to "eight" would have been the defect repeating — it is the third
    transcribed-snapshot defect in this phase after F3(b) and F4.
    No assertion added, and that is **charter-mandated**: charter §5 defers the
    `EXEMPT_DEFINING_MODULE` occurrence-count arm to phase 3-ii. The *rule*
    half is already asserted by the `M1 x DEFINING-MODULE KEY` block inside
    `planted_inputs_discriminate_every_arm` (one of the 14 live arms), which
    the new text cites rather than standing up a second instrument.
    **BOTH ROUND 2's FINDING AND MY FIX BRIEF GOT THE HISTORY WRONG, and you
    should know the correct version:** they said the candidate's own new fence
    test falsified the universal. Measured at `PHASE_BASE_SHA`, `object`
    (bound from `TriggerSourceRead::ExactLive(&GameObject)`) and
    `victim_object` (from `state.objects.get_mut(&victim)`) BOTH denote
    `GameObject`, so the universal was **already false before any phase 3-i
    edit** and the roster concealed it. The fence test added a second,
    independent collision (`fence`/`controllerless`/`decoded`, all
    `StackResolutionEntryFence`). Finding and prescription stand; only the
    attribution was wrong.

L2  Two tests stated a reach they did not assert.
    (a) `crates/phase-llm/src/render/game.rs` — the comment claimed
    `seat_label`'s image was excluded from the absence label "asserted against
    the PRODUCTION function over the whole seat domain", but the `"You"` half
    was asserted against a literal the test wrote, and the loop passed
    `seat.wrapping_add(1)` as viewer, so `player == viewer` was never true and
    the `"You"` arm never executed.
    FIX: both arms now go through the production function over all 256 seats
    (`seat_label(seat, seat)` added beside the existing `seat_label(seat,
    seat+1)`), and the transcribed `"You"` literal is deleted. Genuinely
    discriminating today — the old form provably could not detect the `"You"`
    arm returning the absence spelling.
    (b) `crates/manabrew-compat/src/lib.rs` — the test was named
    `…_and_no_seat_encodes_to_it` while asserting one seat.
    FIX: widened to `0..=u8::MAX`. **CLAIMED PRECISELY, and do not let this be
    relayed as more:** `encode_player_id` is currently branchless, so the 256
    iterations are behaviourally uniform and add **no discrimination at this
    commit** versus the single-seat assertion. What the widening buys is that
    the test's name becomes true by construction rather than by one sampled
    point, and that it reds on a future seat-dependent branch. The executor
    volunteered this limit unprompted; it is recorded, not softened.
    (Note: round 2 said this was "where the sibling test covers `0..=u8::MAX`".
    There is no such sibling in that file — `grep u8::MAX` returns nothing. The
    full-domain sibling is the `phase-llm` test in (a).)

Fix round 2's whole delta is 3 files, +64/−17, and the census file's portion is
**100% `//!` doc lines** (measured: added non-`//!` 0, removed non-`//!` 0).

--------------------------------------------------------------------------------
§6. WHAT YOU ARE DELIBERATELY NOT BEING GIVEN

You are not given the orchestrator's adjudication narrative, the executor's
completeness claims, or any statement that a leg "is green". Round 1 was run
under the same withholding and returned four findings, none a rediscovery. If
you want a figure, measure it. Every figure in this manifest is one you should
contradict if your own measurement disagrees — including the ones in §4.

--------------------------------------------------------------------------------
§7. ENVIRONMENT FACTS YOU WILL OTHERWISE MIS-MEASURE

1. **Tilt is NOT running here.** `tilt get uiresource clippy` exits **127**
   (command not found). CLAUDE.md's "read Tilt logs instead of building" is
   inapplicable in this checkout. Direct cargo, gated by the advisory
   `WORKLIST.md` cargo-lock row on the fork's `main`, is the correct mechanism.
   **The lock row is the ORCHESTRATOR's; do not claim, release, or edit it.**
2. **`cargo-nextest` is not installed.**
3. **`cargo ... --workspace` CANNOT RUN at any commit** in this repo:
   `crates/feed-scraper` → default-featured `reqwest` → `native-tls` →
   `openssl-sys v0.9.116`, with no `libssl-dev` present. It exits **101 with
   ZERO rustc diagnostics**. That is a CANNOT-ANSWER, never a red. Scope every
   cargo command with `-p`.
4. **`client/public/card-data.json` is GITIGNORED and STALE.** It causes exactly
   TWO `-p phase-engine` failures — a `TurnSegment` shape mismatch in `--lib`
   and `unknown variant FlipCoin` in `integration_3`. **Do NOT regenerate it**
   (open user decision, ~99 MB, read by other sessions). Its staleness is the
   CONTROL proving those tests ran at all: **in a clean worktree the export is
   absent and both tests SKIP THEMSELVES and report `ok`** — two silent passes
   where there should be two known failures. This is why Step 5 was deliberately
   run in the implementation worktree against `SKILL.md:184`.
5. **A third failure may appear and is NOT a regression:**
   `game::log::tests::batch_resolution_scales_near_linearly` is an 8s
   WALL-CLOCK threshold. It missed by 1.85% under load and passes in 1.20s
   standalone. **Match failures by KIND, not by count** — expecting exactly 2
   reds spuriously on a contended box.
6. **`cargo test -p phase-engine` FAIL-FASTS after `--lib`** and never reaches
   the shard holding the second export failure. `--no-fail-fast` is mandatory.
7. **The integration tests are SHARDED.** `cr733_resolved_stack_push`'s `mod`
   line is in `tests/integration/shard_2.rs` → binary **`integration_2`**;
   `giada_metallic_mimic` is in `shard_3.rs` → **`integration_3`**. Running
   `--test integration <name>` reports `0 tests ... N filtered out` and reads
   exactly like "this file isn't compiled", which is wrong.
8. **`docs/MagicCompRules.txt` is gitignored and DIFFERS PER WORKTREE** (this
   worktree: md5 `89cb0227aa6a4e0b2510e3b4c4e45cb2`). Carry **rule number +
   quoted sentence, never a line coordinate.** CR numbers on added lines in this
   candidate: 109.1, 112.2, 113.8, 400.7, 405.1, 510.1 — all verified, 0
   unverified. CR 112.2 verbatim: *"A spell's controller is, by default, the
   player who put it on the stack. Every spell has a controller."*
9. **The Oracle parser has MOVED** out of `crates/engine/src/parser/` into the
   `phase-parser` crate. CLAUDE.md's helper table and any pre-move citation are
   stale. No file in this candidate is under a parser path.
10. **`grep` here is ugrep 7.8.4.** It reads nothing and exits 1 if stdout is
    the file it reads. A test-name filter matching nothing exits **0**. A
    `cargo ... | tail` pipeline reports *tail's* exit code. **A comment line
    that WRAPS cannot be grepped as one string** — that is exactly how F3(b)'s
    false "three lines below" survived a `grep -c 'three lines'` returning 0.
11. **Counting test arms is PATTERN-DEPENDENT *AND* LOAD-DEPENDENT.** Cargo
    emits `test <name> has been running for over 60 seconds` for
    `no_tag_is_an_orphan`, and that line does NOT end in `... ok`, so an
    **unanchored** `^test <name>::` count returns **15** for the census's 14
    arms *whenever that notice fires*. It fires when the arm runs inside the
    FULL suite; in a run filtered to the census the binary finishes in ~46s,
    the notice never fires, and the unanchored count returns 14. So: anchored
    on `\.\.\. ok$` → always 14; dedupe by test NAME → always 14; unanchored
    **15 means the arm crossed the threshold, and unanchored 14 is NOT evidence
    that anything changed.** Independent control: `grep -c '#\[test\]'` on the
    shipped census file → 14.
    This figure has now been mis-scoped three times in this run, in both
    directions, each time by someone publishing a correct local measurement
    with a scope it had not earned. Report it with its conditions attached.

12. **ONE KNOWN PRE-EXISTING DEFECT, disclosed so you need not spend the round
    on it — confirm or refute as you like, but it is already carried forward.**
    `defining_module_occurrences` (`…census.rs:1337`, `:1357`; same shape at
    `:1277`) computes `base = recv.rsplit('_').next().unwrap_or(recv)` and then
    `matches!(base, "entry" | "top" | "stack_entry" | "self")`. Since
    `"stack_entry".rsplit('_').next()` is `"entry"`, **the `"stack_entry"` arm
    can never be selected**, nor can any `*_stack_entry` spelling reach it.
    Behaviour is unaffected (such receivers are admitted by the first arm), so
    it is cosmetic, but the module doc enumerates the whitelist as four names
    when it is effectively three. **Deliberately NOT fixed in this phase:** no
    finding covers it, it is pre-existing production census logic, and neither
    rustc nor clippy flags unreachable string patterns in `matches!`. The doc
    is right about intent and wrong about effect, so the repair belongs in the
    code rather than the comment — which is why "fixing" the doc's four-name
    list would be the wrong move.

13. **Line numbers moved.** Fix round 2's census module-doc insertion shifted
    everything below it by **+22** in that file. Re-grep; do not reuse any
    coordinate taken before this candidate.
14. **Cargo discipline:** `CARGO_TARGET_DIR=/home/rajah/.cache/cargo-target-onstack-3a
    CARGO_INCREMENTAL=0 flock /tmp/claude-1000/cargo.lock nice -n 19 cargo ...`
    — **each leg its OWN flock**, never one flock wrapped around a whole pass.
    `cargo fmt` compiles nothing and needs no lock. **NEVER `cargo clean`,
    NEVER `cargo-sweep`** while other sessions share `~/.cargo`.
15. **Multi-agent safety.** Other agents work sibling worktrees concurrently.
    Do not revert, rewrite, or `git checkout`/`restore`/`reset` anything you did
    not write. **Never `git stash`** — the stash stack is shared across
    worktrees. Treat every line you did not write as load-bearing.
16. **Out of scope entirely:** PRs #8896, #8899, #8911, #8901 and their
    worktrees belong to another agent's work. Do not touch them.

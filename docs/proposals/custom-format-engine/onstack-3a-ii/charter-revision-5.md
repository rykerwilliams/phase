# CHARTER REVISION 5 — `onstack-3a-ii` — split of phase 3

`/engine-planner`, **charter mode**. Output is a charter revision, not a plan. This is a
**revision of revision 4, not a rewrite.** Round 3 executed all three V-DEST commands,
re-ran §2.3's classifier verbatim and reproduced its cells exactly (231 / 85,
`18/52/32/49/2/2/21/0/55`), re-ran the member-keyed reverse sweep (10 of 10), confirmed the
vacuity argument, verified every CR citation including the 608.2h correction, re-derived the
recursive gate (9 / 8 / 5–7, margins 4 / 5 / 6), and found **all of R2-A–R2-G and all three
round-2 minors disposed of with none repaired on a false ground.** All of that is preserved.
Phases 1 and 2 are untouched and remain ACCEPTED. The three-way split stands; all three
reviewers decline to re-cut it.

Revision 4's text is **carried except where this document names a change.** Every change is
named in **§17** (round 3's six findings and four minors), in §16 (round 2's seven and three),
in §10 (round 1's eight), or in §9 (revision 2's dispositions). Nothing is silently dropped.

**Loop state. Rounds 1, 2 and 3 are spent; the review of this document is ROUND 4, the LAST.**
Round 3 was asked directly and answered *"Can one further revision close this loop? Yes, and I
would expect it to"*, on the ground that every finding is a local edit moving no figure, no
seam, no T2 count and not the split. **This revision closes them and re-derives nothing.**

**The shaping instruction, which is round 3's own summary: the defect class has MIGRATED, not
survived.** Round 2's findings were closure terms asserted in prose where a command should
run; revision 4 ran the commands, and the errors moved into the **hand-written member lists
beside them** — R3-B's 17, R3-D's five siblings, minor 3's six tokens — three of which sat in
§14's MEASURED list. **Revision 5's organizing repair: every surviving enumeration in this
document is keyed to the command that regenerates it, and §14's MEASURED list is audited
against that standard** (§14.1). Where only a figure carries the information, the command is
beside it. Where a snapshot was falsified, it is **reformulated, not refreshed.**

---

## §0. IDENTITY AND MEASUREMENT PROVENANCE

| thing | measured by me | prior statement | verdict |
|---|---|---|---|
| worktree HEAD | `ce36259618e94c4dd6854ae3c524b073585140cd` | `PHASE_3_BASE` | ✅ |
| porcelain | clean (0 lines) | must stay clean | ✅ **and still clean on exit** |
| `docs/MagicCompRules.txt` md5 | `89cb0227aa6a4e0b2510e3b4c4e45cb2` | same | ✅ |
| `phase-charter-round-13` | 3111 lines, md5 `c675ebc4864513e4d1f2665c06765981` | same | ✅ |
| `phase-charter-FROZEN` md5 | `3f38769f9c68ada8471fd88e44ebb2b2` == `phase-charter-round-5`, 1519 lines | the trap | ✅ reproduces |
| `phase-charter-revision-4` | 1816 lines, md5 `b91abddbf8530283460aeffb9c66703e` | same | ✅ |
| `phase-charter-revision-4-review-round-3` | 129 lines, sha256 `6ddcf0d63127618c` | same | ✅ |

**How I identified the frozen charter, stated because the filename cannot:**
`phase-charter-FROZEN` is **not** the frozen charter — it is byte-identical to
`phase-charter-round-5`, 1519 lines against round 13's 3111, and rounds 9–13 *all* open
`# Phase Charter (round 8)`. I took `phase-charter-round-13` on the **paired `-review-4`
verdict file + line count + md5** triple, never the filename and never the header.

Precedence applied, and it is **not "last wins"**: round 13 → `phase-charter-revision-1-round-3`
(on direct disagreement with round 13) → errata **E1–E8** (on every clause they name).
**E6 and E8 are user authorizations**; nothing here works around, edits, or requires
reversing either. `phase-3-planner-inputs:14-18` states the governing set as E1–E7 and is
**stale on E8**. `phase-charter-revision-1` and `-round-2` are SUPERSEDED and are cited
nowhere.

**Every code coordinate in this revision was read by me in
`/home/rajah/git/phase/.claude/worktrees/onstack-3a` at `ce362596`.** Every CR number was
re-verified in **that worktree's** rules copy (md5 `89cb0227…`, gitignored, differs per
worktree) as **rule number + quoted sentence, never a line coordinate.**

**Every command published in this document was executed by me at this base, including the
three new ones** (`CMD-16`, `CMD-OPT`, `CMD-FENCE-OPT` — §14.1). **I ran zero compiling cargo
commands and did not claim the cargo lock. I wrote no code, edited no source file, and both
the worktree and the main checkout are clean.** Read-only discovery only (`git grep`, `sed`,
`awk`, `cmp`, `md5sum`, `wc`).

### 0.1 A SECOND INSTRUMENT ERROR OF THIS RUN'S, AND IT IS NOT MINE OR THE REVIEWER'S ALONE — the skill file differs per checkout

Revision 4 recorded an instrument error of its own (a `^<n>\.` CR anchor that silently returns
nothing for lettered sub-rules, because they carry no trailing period). **Revision 5 records a
second, and it is the one that produced round 3's only wrong finding.** Measured by me, both
copies, directly:

| copy | the T2 clause | reads | protocol-version exclusion |
|---|---|---|---|
| **MAIN checkout** `/home/rajah/git/phase/.claude/skills/engine-implementer/SKILL.md` | **line 56** | *"…the `en` locale counts; its **six** mirrors add nothing"* | **absent** (`git grep -c "protocol-version surfaces"` → no match) |
| **WORKTREE** `…/.claude/worktrees/onstack-3a/.claude/skills/…/SKILL.md` at `ce362596` | **line 176** | *"…the `en` locale counts; its mirrors add nothing"* — **no "six"** | **present** (count 1) |

`cmp` on the two files: **differ, at byte 102, line 3.** So revision 4's citation
(`SKILL.md:56`, *"its six mirrors add nothing"*) is a **verbatim quotation of a real sentence
at the correct line of the main checkout's copy**, and round 3 measured the *worktree's* copy
and read a faithful quotation as a one-word insertion. **R3-C's central charge — quote
fabrication — does not survive, and §17/R3-C disposes of it on that ground rather than as
stated.**

**What the error actually is, and it is this run's own standing lesson applied one file over:**
neither document named which copy. The rules text already differs per worktree and this
document says so in §0; **a skill file differs the same way and nobody checked.** The repair
is structural, not local: **every quotation in this revision of a per-checkout file names the
checkout as well as the line** (§1, §17/R3-C). A quotation carrying a coordinate but no
checkout is how a version-skew defect gets minted.

**And it hid a live clause, which is the part that matters for the charter**: the worktree's
copy — the one that governs the checkout in which every measurement in this run was taken —
excludes **protocol-version surfaces** from T2 **outright**, a clause main's copy does not
carry at all. That exclusion is a **new phase-4 input no document in the governing set
carries**, and §1.1 states it with my own reading of its consequence, which I settled by
reading rather than deferring.

---

## §1. THE FIRING AND THE COUNTING RULE — CARRIED SETTLED, NOT RE-LITIGATED

Carried from revision 4 §1, revision 3 §1, Entry 236 §C and two rounds of re-verification
without re-derivation:

- T2's term of art is **scope paths** (round 13 `:2952`), with test fixtures and regenerated
  pipeline data excluded outright, committed generated artifacts and translation mirrors
  grouped with their authored source, and directory entries expanded before grouping.
- `:2976` reads inline `#[cfg(test)]` modules *"are neither separate paths nor test **files**"*.
  First clause stops them adding paths; second stops them excusing the enclosing production file.
- **THE DECIDED RULE (reading X): a production file whose only change is inside its inline
  `#[cfg(test)]` module DOES count as a T2 scope path.** Adjudicated against the
  orchestrator's own preferred reading. Applied here, once, to every file. Not relitigated.
- **Claim 6 moves no T2 figure** (`:2987-2993`: *"No unit, no path; phase 3's T2 figure of 8
  is unchanged"*). The plan's F1, which ties the verdict to claim 6, is false and is not
  carried forward.
- **Phase 3 as chartered: T1 = 5, T2 = 17. The conjunction FIRES.** Routing warrant: round 13
  `:3104-3106`. Zero landed phase-3 candidates → clean split, no truncate/restart machinery.
- **Revision-cycle budget.** `phase-3-planner-inputs:174-179`: *"A further revision opens a
  further loop. Reading these as one global allowance is wrong."* **Revision 5 is inside
  revision 2's already-authorized loop and needs no new authorization. It grants nothing
  further**, and I do not read it as doing so.

**One clause of the counting rule has no subject in this run, and the ground for saying so is
round 13 alone (R2-D, corrected at R3-C).** Round 13 `:2956-2957`, verified verbatim by me in
the run record at md5 `c675ebc4…`:

> *"**No run in this charter carries a committed generated artifact or an i18n mirror** (phase
> 3's claim 4 keeps it that way), so no grouping reduces any count."*

**That sentence carries the whole conclusion by itself.** `client/src/adapter/types.ts` is
neither a committed generated artifact (`protocol:generate` emits only
`client/src/adapter/generated/interaction/`, measured at `client/package.json:13`) nor a
same-basename locale mirror, **so the grouping clause genuinely has no subject here, and
counting `types.ts` as its own path is not merely "the conservative direction" — it is the only
reading the clause supports.** This strengthens §5.6, §6.6 and §8 and changes no figure. Its
consequence for R1's label is §4.1's.

**Revision 4 supported that reading with a second citation; revision 5 keeps the citation, names
its checkout, and records that it was never load-bearing.** Revision 4 wrote that *"this
project's own rendering of the same rule (`.claude/skills/engine-implementer/SKILL.md:56`)"*
reads *"same-basename translation mirrors group with the authored file (the `en` locale counts;
its six mirrors add nothing)"* — i.e. **"translation mirror" denotes a LOCALE mirror.** That
quotation is verbatim-correct **of the MAIN checkout's copy, at line 56** (§0.1). **The
worktree's copy, at line 176, renders the same clause without "six"** — and the locale reading
survives in both copies, because both say *"same-basename translation mirrors group with the
authored file (the `en` locale counts…)"*. **So the point the citation was making holds under
either copy, and the conclusion rests on round 13 regardless.** The gate's authority for this
run is round 13 `:2952-2954`; the skill file is not a governing document for it.

### 1.1 THE PROTOCOL-VERSION EXCLUSION — a NEW phase-4 input, named, with its consequence settled by reading

The worktree's copy carries a T2 exclusion main's copy does not, quoted verbatim with its
checkout named:

> *"…test fixtures (regardless of authorship or commit status), uncommitted/regenerated
> pipeline data, and **protocol-version surfaces** (files whose only change moves a
> protocol/wire version number — the version constant and the scripts and tests that restate
> or pin it; a file that also changes a serialized type or its handling still counts) are
> excluded outright…"*
> — `…/worktrees/onstack-3a/.claude/skills/engine-implementer/SKILL.md:176` at `ce362596`

**Three things follow, and I settle all three here rather than hand a reviewer a question.**

**(a) It is not binding on this run's counts, and the precedence that says so is explicit.**
The governing authority for T2 in this run is the frozen charter, round 13 `:2951-2955`, which
carries **neither** "six" **nor** this exclusion (verified by me, verbatim, above). Precedence
is round 13 → revision 1 round 3 → E1–E8; a skill file appears nowhere in it. **So no figure
in this charter is recomputed under the exclusion, and §8's table is unchanged.**

**(b) It moves no phase-3 figure, and this is the enumeration rather than an assurance.** A
protocol-version surface is a file *whose only change moves a protocol/wire version number*.
Checked against all three sub-phase scope lists: 3-i's nine (§5.2) are the fence/bridge file,
four other engine files, two `phase-llm` files, manabrew, and the display mirror — **none is a
version constant, script or pin**, and `types.ts` changes a serialized type's mirror, which the
clause's own final proviso keeps counting. 3-ii's eight (§6.2) and 3-iii's five (§7.2) likewise
hold no version surface; **§5.4 defers `PROTOCOL_VERSION` and every protocol surface to phase
4 outright**, which is exactly why none of them is in a phase-3 scope. **T2 = 9 / 8 / 5–7
unchanged under either copy.**

**(c) For PHASE 4 it is load-bearing, it cuts the count, and it cuts it AWAY from the
threshold — so the verdict is insensitive and no re-adjudication is owed.** Phase 4's T2 of 8
is the eight production paths of round 13's scope rule (`:2694-2706`, read by me). Classified
against the exclusion:

| phase-4 scope path | protocol-version surface? | counts under the worktree copy? |
|---|---|---|
| `crates/engine/src/game/stack.rs` — the resolved-push precondition | no | **yes** |
| `crates/engine/src/types/resolved_commands.rs` — one new replay-invariant error variant | no | **yes** |
| `crates/engine/src/types/game_state.rs` — the persisted-restore refusal + the write authority's kind match | no | **yes** |
| `crates/lobby-broker/src/protocol.rs` — the bump | **yes**, version constant | no |
| `crates/server-core/src/protocol.rs` — the bump | **yes**, version constant | no |
| `client/src/adapter/ws-adapter.ts` — the bump | **yes**, version constant | no |
| `client/src/network/protocol.ts` — the bump + its version-history entry | **yes**, the constant and the prose that restates it | no |
| `scripts/check-protocol-version.mjs` — the checker | **yes**, named by the clause (*"the scripts and tests that restate or pin it"*) | no |

Round 13's own phase-4 goal supplies the discriminator and makes this a reading rather than a
judgement: *"**Nothing here changes a serialized shape; the shapes landed in phase 3.**"*
The clause's proviso — *"a file that also changes a serialized type or its handling still
counts"* — therefore cannot rescue any of the five. The two registries §11 item 6 adds
(`protocol/baseline.json` and one new `protocol/changes/` record) are declarations *of* the
bump and change no serialized type either, so they are excluded on the same ground and add
nothing back.

**So phase 4's T2 is 8 under round 13 (which governs) and 3 under the worktree's skill copy.
T1 = 4 either way. The conjunction FAILS under both — margin 5 becomes margin 10.** The
exclusion can only ever *lower* a count, so **no reading of it can fire a phase-fit trigger**,
which is why this is settled here and not deferred as a question. **What phase 4 inherits is
the obligation to say which figure it used**, not an open adjudication: §11 item 7.

---

## §2. THE §(e) ENUMERATION — SUBSTANCE CARRIED, AUDITABILITY RUNNABLE

`phase-3-planner-inputs` §(e) obliges, in bold, *"an enumeration of the population by SHAPE,
derived from the definition of the hazard rather than from the two instances already known"*,
budgeted *"as phase 3's first act"*, with *"no text-derived cardinality"*. These are
**affirmative obligations, not permissions.** Revision 2 discharged the substance; revision 3
re-expressed it as a partition; revision 4 replaced the instrument with one it executed and
round 3 **reproduced every cell of it verbatim.** Carried unchanged except where §2.2 names a
correction.

### 2.1 The hazard's definition and the taxonomy derived from it — CARRIED UNCHANGED

Definition: after the widening a controller value is `Option<PlayerId>`; a site **fails open**
iff the absent value `None` satisfies the predicate the site asserts, so the site passes while
asserting nothing. Derived from that definition, fail-open decomposes into exactly **two
mechanisms**:

| mech | why absence satisfies the predicate | spellings |
|---|---|---|
| **(i) absence is an accepted value** | `None` is in the predicate's truth set | `a == b` with both sides nullable; `assert_ne!(x, Some(p))`; `x != Some(p)`; `is_none()`; `!x.is_some_and(..)`; `!matches!(x, Some(p) if ..)`; `!set.contains(&Some(p))`; `.filter(..).count() == 0`; `.position(..).is_none()` |
| **(ii) absence removes the subject** | the narrowing drops the element or skips the body, so a universal or emptiness assertion over the remainder passes with nothing in it | `if let Some(c) = ..` guarding an assert; `.filter_map(..)` → `is_empty()`/`.all(..)`; `for c in opt { assert… }`; `.flatten()` into an emptiness test |

**§(e) names only two members of mechanism (i)** (equality, exclusion). **Mechanism (ii) is
not named in §(e) at all**, and it is the one that produces silent *behavioural* change rather
than only a weak test.

**A third population §(e) does not reach, carried.** The hazard is keyed to the *accessor*;
phase 3 also re-types serialized **destinations**, whose consumers are a separate population
with a different instrument. Measured member, in TypeScript:
`client/src/components/stack/StackEntry.tsx:212` is
`liveController === playerId ? t("stack.controllerYou") : t("stack.controllerOpp")`, and
`:215-218` repeats the comparison for `controllerInitial`, interpolating
`{ seat: liveController }`. With `liveController: PlayerId | null` both send absence down the
**opponent** branch, and **`tsc` does not flag either** — comparing `PlayerId | null` with
`PlayerId` is legal under `"strict": true` (measured at `client/tsconfig.app.json:16` and
`client/tsconfig.node.json:14`). **That half of the population has no compiler instrument at
all**, which §(e)'s *"the instrument is a build"* framing conceals.

**The sharp form of the TS instrument gap, which is B-A's root cause.** `tsc` instruments
**consumers** and nothing instruments **mirrors**: `client/package.json:13` shows
`protocol:generate` emits only `client/src/adapter/generated/interaction/`, so
`client/src/adapter/types.ts` is hand-written and **no build or test enforces Rust↔TS
parity** — while `type-check`, `lint`, `build` and `test` all run `tsc`, so a *consumer*
break does gate CI. B-A was a mirror-drift defect whose only visible symptom was a consumer
break. **The root cause extends one step further, and revision 5 keeps all four layers plus
the fifth round 3 exposed: nothing instruments a mirror, nothing instruments a
hand-maintained protocol declaration, nothing instruments a prose claim — and nothing
instruments a per-checkout skill file either (§0.1).** The closure in §5.6 carries the first
four; the fifth is a documentation discipline, stated in §0.1 and applied throughout.

### 2.2 §(e)'s prescribed instrument does not enumerate its own population — CARRIED, with the bridge's figure CORRECTED to 16 (R3-B)

§(e) says *"`E0308` at every use site… **Phase 3's enumeration instrument is a build, not a
grep.**"* **One instrument, two populations, and it reaches exactly one of them:**

- **The destination population** — the sites that consumed the *bare* bridge
  `controller_for_unwidened_representation() -> PlayerId`. These **do** change type and the
  compiler **does** enumerate them. **Re-measured**, so "ALL SEVEN" is TRUE for production
  callers — discharging §(b)'s obligation to re-measure rather than quote:
  `derived_views.rs:2823`, `scenario.rs:4584`, `stack.rs:456`, `game_state.rs:21505`,
  `manabrew-compat/src/lib.rs:3598`, `phase-llm/src/game_decision.rs:181`,
  `phase-llm/src/render/game.rs:160`.
- **The assertion population** — every site that already consumed
  `by_default_controller() -> Option<PlayerId>`. Phase 1 routed these deliberately and the
  widening **keeps that signature**, so no use site's type changes and the compiler says
  nothing. This is the §(e) population.

**THE BRIDGE HAS 16 OCCURRENCES, NOT 17 (R3-B). The 17 was an ASSEMBLED figure and assembled
figures double-count; asked as a count, it is 16.** The 17 was `7 callers + game_state×6 +
census×4`, which **double-counts `game_state.rs:21505`** — simultaneously one of the seven
production callers *and* one of `game_state.rs`'s six occurrences. **Revision 4's own §14
kind-enumeration already summed to 16**, so the document disagreed with itself and the prose
figure was the wrong half. The figure is keyed to a command and will not be carried as prose
again:

```sh
# CMD-16 — the bridge's occurrence TOTAL, asked as a total and never assembled.
git grep -o "controller_for_unwidened_representation" -- crates client | wc -l
#   → 16 at ce362596
git grep -o "controller_for_unwidened_representation" -- crates client \
  | cut -d: -f1 | sort | uniq -c
#   → derived_views 1 / scenario 1 / stack 1 / game_state 6 /
#     census 4 / manabrew-compat 1 / game_decision 1 / render/game 1
```

**This is the instrument lesson of this loop, third occurrence, and it is now stated as a rule
binding every figure in this document: a figure assembled from per-class counts can
double-count a member belonging to two classes, so ask for the total directly.** Its two
siblings are already on the record: a `grep -o | sort | uniq -c` histogram **cannot report a
zero** (so an absence is asked directly — §14.1's `CMD-FENCE-OPT` carries a paired positive for
exactly this reason), and a window key is not a classifier (§2.3).

**The corrected taxonomy is by KIND rather than by count, and it sums to CMD-16's 16.**
Measured, every occurrence read:

| kind | members | count | 3-i's obligation |
|---|---|---|---|
| **compiler-forced call sites** | the 7 production callers above | 7 | widen / consume the `Option` (§5.1) |
| **the declaration** | `game_state.rs:21973-21975`, body `self.controller` at `:21974` | 1 | deleted |
| **inline-test callers** | `game_state.rs:59616`, `:59640` | 2 | re-expressed; test content, no path added |
| **live-codebase KEYS** | census `:982` (`READER_NEEDLES` literal), census `:808` (`EXEMPT_DEFINING_MODULE` entry) | 2 | edited — orphan keys with no possible occupancy (M-A, M10) |
| **live-codebase CLAIMS** | census `:84` (module `//!` identity roster), `game_state.rs:22026` + `:22043` (the instrument reader's cross-references) | 3 | edited — the referent disappears (§17/R3-B, §16/R2-A) |
| **synthetic PLANT fixtures** | census `:5587` | 1 | **deliberately left** — a plant's string is input to the instrument, never a claim (§16/R2-A) |
| | **TOTAL** | **16** | = CMD-16 |

**The six name-free prose claims are NOT occurrences of the name and are counted nowhere
above** — `game_state.rs:59602`, `:59613`, `:59638`, census `:809`, `:817`, `:820`, each
spelling *"the term-3 bridge"* or a synonym. They are **invisible to every name-keyed command
in this document**, which is why they are enumerated separately (§5.2, §15) and why §15's
prose layer was revision 4's named weakest link. Round 3 settled that layer; §17/R3-E carries
its result.

§(f) and §(g)'s E0308 backstop is real for the first kind and absent for the assertion
population. §(h) is the first measured hole in it; §2.1's TS members are the second, and no
Rust build can ever close those.
### 2.3 THE POPULATION BY SHAPE — A PARTITION WITH A CLASSIFIER THAT RUNS, REPRODUCED BY ROUND 3

**M-D's figure half is repaired and now independently confirmed four times; its auditability
half was repaired in revision 4 by a classifier that was executed, and ROUND 3 RE-RAN THAT
CLASSIFIER VERBATIM AND REPRODUCED EVERY CELL** (231 lines / 85 files, cells
`18 / 52 / 32 / 49 / 2 / 2 / 21 / 0 / 55`). **Nothing in §2.3 is re-opened.** Round 2 was right
that revision 3's awk does not run: `:194` ends `{c="1-comment-or-doc"; next_}` (`next_` is not
awk's `next`, so the class-1 rule could never stop and first-match-wins did not hold) and
`:195` is a literal `...'`, a syntax error. Under this document's own M8 rule and `§(zz.3)`,
that was a snapshot wearing a command's clothes.

**Instrument** (scope `crates` + `client`, at `ce362596`):
`git grep -n -F 'by_default_controller()' -- crates client`
→ **231 lines in 85 files** (`wc -l` = 231; `cut -d: -f1 | sort -u | wc -l` = 85).
**Revision 2's "88 files" is WRONG; 85 is right.**

**THE CLASSIFIER. Its class-1 predicate is stated in pattern form, because that predicate is
the partition's one free parameter and it is where all three independent runs disagreed:**

```sh
git grep -n -F 'by_default_controller()' -- crates client | awk '
{
  line = $0; sub(/^[^:]*:[0-9]+:/, "", line)
  # CODE HALF: truncate at the first "//" that is NOT inside a string literal.
  n = split(line, ch, ""); inq = 0; code = ""
  for (i = 1; i <= n; i++) {
    c = ch[i]
    if (c == "\"" && (i == 1 || ch[i-1] != "\\")) inq = 1 - inq
    if (!inq && c == "/" && ch[i+1] == "/") break
    code = code c
  }
  in_code = (index(code, "by_default_controller()") > 0)
  is_str  = (line ~ /"[^"]*by_default_controller\(/)   # a FIXTURE string, not a call
  if (!in_code || is_str)                             c = "1-comment-or-constant"
  else if (code ~ /assert_(eq|ne)!/)                   c = "2-assert"
  else if (code ~ /\.expect\(|\.unwrap\(\)/)           c = "3-totaling"
  else if (code ~ /[!=]= *Some\(/)                     c = "4-eq-some"
  else if (code ~ /is_some_and/)                       c = "5-is_some_and"
  else if (code ~ /\.filter\(/)                        c = "6-filter"
  else if (code ~ /\.map\(|\.filter_map\(|\.collect/)  c = "7-derived"
  else if (code ~ /\.all\(/)                           c = "8-all"
  else                                                 c = "9-residue"
  cnt[c]++; total++
}
END { for (k in cnt) printf "%-22s %d\n", k, cnt[k] | "sort"
      close("sort"); printf "TOTAL                  %d\n", total }'
```

| # | class | rev 3 | round 2 | **rev 4, executed** | **round 3, re-run** | disposition |
|---|---|---|---|---|---|---|
| 1 | comment / doc / fixture-string | 12 | 13 | **18** | **18** | not sites |
| 2 | `assert_eq!` / `assert_ne!` | 55 | 55 | **52** | **52** | all but one fail-CLOSED by an explicit `Some(` literal |
| 3 | totaling `.expect(` / `.unwrap()` | 33 | 32 | **32** | **32** | term-5 sites, policed by `no_reader_line_totals_the_option_into_a_seat` |
| 4 | `== Some(` / `!= Some(` | 49 | 49 | **49** | **49** | absence ⇒ false ⇒ fail-CLOSED |
| 5 | `is_some_and` | 2 | 2 | **2** | **2** | absence ⇒ false ⇒ fail-CLOSED |
| 6 | `.filter(` | 2 | 2 | **2** | **2** | inside the term-1b/term-2 tagged set |
| 7 | derived `.map`/`.filter_map`/`.collect` | 21 | 21 | **21** | **21** | resolved below |
| 8 | `.all(` | 0 | 0 | **0** | **0** | — |
| 9 | residue | 57 | 57 | **55** | **55** | resolved below |
| | **TOTAL** | 231 | 231 | **231** | **231** | — |

**THE FINDING THAT MATTERS, AND NEITHER ROUND 1 NOR 2 FOUND IT: "partitions to 231 exactly" is
VACUOUS, and round 3 confirmed the argument.** Any total function from 231 grep lines into
nine classes sums to 231. The sum is an identity of first-match-wins, not a closure check, so
it confirms nothing — and round 2 reproducing 231 was guaranteed before it ran. **Revision 3's
headline check stays withdrawn as a check** (the partition is kept as the *presentation*). The
informative content is the cells, and the cells **now reproduce**, because revision 4 published
the predicate that is the free parameter: round 3 re-ran it and returned the same nine cells.
That is the difference between a published figure and a published instrument.

**Why revision 4's cells differ from revisions 2 and 3, measured line by line, so the parameter
is visible rather than disputed.** Class 1 holds 18 members: **10 genuine comment/doc lines**
plus **6 census fixture strings** that *construct* the reader token rather than call it
(`census:898`, `:903`, `:4221`, `:5466`, `:5509`, `:5510`). Three of those six quote
`assert_eq!` *inside the string* (`:898`, `:903`, `:5510`) and one quotes `.unwrap()`
(`:5509`) — so a classifier keyed on the raw line puts synthetic fixture text into the
assert and totaling classes. **Revision 3's class 2 of 55 therefore counts ~3 strings that
are not assertions at all, and its class 1 note "includes the census's own 2 `format!`
constructions" undercounts them by four.** It is also a genuine conflict of doctrine, not an
error: the census's **own** code-half rule (`:5662-5684`, verified) says *"a needle in a
trailing comment is not a member, and a needle after a `//` inside a STRING LITERAL still is
(fail-closed)"* — the census counts fixture strings **in**, deliberately, because its question
is evasion-detection. §2.3's question is the fail-open **site** population, for which they are
not sites. **Two questions, two correct answers, one key: that is the defect.** Both are
stated.

**WHAT THE OBJECT OF THE PARTITION IS, said plainly (R2-C(iii)).** It partitions **grep
lines, not sites.** §2.3 itself says the residue is *"overwhelmingly continuation lines of
classes 2–7"*, so one logical site contributes a line to class 2 **and** a line to class 9.
`rustfmt` splits a multi-line call, so a line-keyed classifier splits one logical site —
**which is B-C(a)'s defect one layer up**, and the census states the lesson in capitals about
its own arm (`:3270-3283`). **No class figure is a site population, and no class figure is a
population at all**: `phase-3-planner-inputs:282` calls its 21 *"a LOWER BOUND, not a
population"*, so even the two cells that match a governing figure match a *bound*. The
document asserts no site cardinality anywhere except §2.4's one, which is derived by reading.

**THE DECISION-BEARING CELL IS CELL-INDEPENDENT, which is why §2.4 survives all of this**, and
round 3 regenerated it too:

```sh
# every assert-class member lacking an explicit `Some(` comparand
git grep -n -F 'by_default_controller()' -- crates client \
  | grep -E 'assert_(eq|ne)!' | grep -v 'Some('
```
→ **exactly one line**, `tests/integration/cr733_resolved_stack_push.rs:151`
(`assert_eq!(push.entry.by_default_controller(), landed_controller);`), whose presence guard is
verbatim at `:146-150`: `let landed_controller = landed.by_default_controller();` then
`assert!(landed_controller.is_some(), "CR 112.2: the landed spell has a by-default controller")`.
**Already closed; do not re-close** (`phase-3-planner-inputs:301-307`). The predicate change
that moved six lines did **not** move this result, and round 3 reproducing it under a third
predicate is what makes the claim durable rather than a snapshot.

**The residue, resolved rather than left a remainder** (carried, re-read):

- **A centralized narrowing authority, and this is the decision-bearing find.**
  `game_state.rs:22167` is
  `pub fn controlled_by_other_seat(controller: Option<PlayerId>, seat: PlayerId) -> bool { controller.is_some_and(|c| c != seat) }`
  — **15 occurrences workspace-wide** (`git grep -c 'controlled_by_other_seat(' -- crates`),
  with its absent verdict pinned at the value level by
  `controlled_by_other_seat_answers_false_for_an_absent_controller` (`:59686`), which asserts
  the absent case **plus two paired positive reach-guards**. Its own rustdoc calls it
  *"the one instrument that discriminates this spelling before a controllerless object
  exists."* **This is why the exclusion-shape population is 0 and stays 0: phase 1
  centralized the exclusion question into one tested helper instead of leaving `!=` at each
  call site.**
- **Mechanism-(ii) members, each already declaring its disposition.** `planner/mod.rs:460`
  (`if let Some(c) = entry.by_default_controller() { c.hash(..) }`) is **production** and
  carries an in-code `DEFERRED(phase 3)` naming term 4's second obligation — V-TR1/2/3's
  subject in 3-ii, not a new fail-open. `epic_tests.rs:886` is the same shape in a test.
  `game/layers.rs`'s two stack-bases members declare `absence=skip` in their own tags and
  are the term-6 re-check's subject.
- **An `Option`-shaped alias whose uses narrow.** `targeting.rs:3660`
  (`let by_default = entry.by_default_controller();`) is documented in place as answering
  *"NOTHING on its own; each USE narrows, per claim 6(e)'s alias rule"*. The §(e)
  *"grep cannot follow a value past its binding"* case, in production, already resolved by
  the code.
- **The split-chain shape the census names.** `ai_support/evoke.rs:361` is
  `.by_default_controller()` on its own line with `.is_some_and(..)` below — literally the
  site census `:3277` cites as *"`ai_support/evoke.rs` already carries the split shape."*
  Fail-closed; V-2-RH's subject in 3-iii.

**Class 7's 21 producers, carried:** 16 have a local consumer comparing against explicit
`Some(..)` literals ⇒ fail-CLOSED; 2 are the `layers.rs` mechanism-(ii) members; 1 is
`trigger_batch_after_sba.rs:532`, the round-21 witness, **already closed with a reach guard
plus a paired positive** — `phase-3-planner-inputs:301-307` says do not re-close it, and this
revision does not; 2 are cross-function helpers (`trigger_controllers`,
`triggered_stack_entries`) whose consumers resolve to literal `Some(..)` comparands or test
cardinality only over a cardinality-preserving `.map` (inert in both directions). The 9 tuple
producers compare against caller-built literal vectors of explicit `Some(..)`.
`announcement_trigger_collection.rs:66` is produced into a tuple and discarded with `_` by
`stack_triggers_from`'s `.filter(|(kind, src, _)| …)` — **produced, never consumed, cannot
fail open.**

**The reviewer's 23 for class 7 was a path-match artifact** and revision 2's 21 is right: an
unanchored `collect` pattern matches the *filename* `announcement_trigger_collection.rs`, whose
`:66` and `:1037` are the two extra lines, both already dispositioned. Dot-anchored (`\.map\(`,
`\.filter_map\(`, `\.collect`) = 21, which is also `phase-3-planner-inputs:282`'s figure.
**`grep` here is ugrep 7.8.4 and this is exactly why every pattern in this document is
anchored.**

### 2.4 THE RESULT, and the reachability fact that is the decision-bearing half

**The direct and derived fail-open population across all 231 accessor lines is ONE site, and
it is already closed** (`cr733_resolved_stack_push.rs:151`, guarded at `:146-150`), regenerated
above by a command that runs and confirmed under three differing predicates. Mechanism (ii)
adds the two `layers.rs` production members and `planner/mod.rs:460`, all three already
declaring their disposition in-code. The TS destination members (§2.1) are uninstrumented by
any build and are repaired in 3-ii.

**And the population's *reachability* is gated by claim 7, which reframes it entirely.**
Charter claim 7 (`:2504-2512`): *"**That no production path constructs a controllerless
entry in this run** — the second constructor's only callers are tests until the 3c push and
the 3d gate flip."* A site can only fail open on a board where a controllerless entry is
**present**. In phase 3 that set is exactly the tests that themselves call
`StackEntry::combat_damage(`. **Every other one of the 231 lines is inert until 3c.**

Measured, so this is not an argument: `tests/integration/combat_damage_stack_object.rs`
(775 lines, 11 `#[test]`s, 17 calls to the `combat_damage_entry` helper) contains **zero**
assertions on a combat-damage entry's controller — round 3 re-measured this and reported its
`controller` tokens are `triggered_entry`/`activated_entry` parameters and two prose lines. So
converting the helper makes 17 entries controllerless and **weakens no assertion in that file.**

**Therefore the §(e) hazard, as it bears on phase 3, is small, concentrated, and localized in
the sub-phase that first constructs a controllerless entry — not diffuse across 231 sites.**
That is the fact that chose the seams in §3.

**What I did not do, labelled:** I did not build the standing gate §(e) contemplates
(*"the gate has to be built; it does not exist today"*); its attribution is §7.4. I did not
individually re-measure class 6's two `.filter(` enclosing-expression polarities; they sit
inside the term-1b/term-2 tagged set whose per-shape legs are the gate, and I note the
dependency rather than assert the verdict.

---

## §3. THE SEAM — MEASURED, WITH THE PROBE'S FULL ACCOUNTING CARRIED (R2-F)

Revision 2 §14 named the 3-i seam the document's weakest link and asked that it be settled
first. **It has been, by probe.** Entry 238 §A: the seven representation destinations widen
to `Option<PlayerId>` with `StackEntry.controller` left a bare private `PlayerId`, producing
a **green tree, `tsc` exit 0, and a test accounting of `passed=28779 failed=6 ignored=19`.**
Round 3 confirmed revision 4 carries that figure with its split at every point of use and
**did not re-probe it, per instruction. Neither did I. Do not re-probe it.**

**The six failures are carried at every point of use, not 190 lines later (R2-F).** The figure
is **`28779 / 6 / 19`, and the 6 are `2 known card-data + 4 census arms`** (§3, §5.3, §10/M-B,
§14). The 2 are the stale-`client/public/card-data.json` failures, out of span, not fixed and
**not regenerated**; the 4 are census arms whose work is in bounds (§5.2 carries the census and
§10/M-A warrants the needle narrowing), which is why M-B's repair is to the *claim* and not to
the scope.

**Which half is verified and which is testimony, carried because Entry 238 §A separates them
and flattening it would lose the distinction:** independently verified — the build log's
sentinel and zero-error counts over the worktree's own absolute paths, the test accounting
summed from `leg2b.log`, `tsc` exit 0, the destination set by grep, and the byte-exact revert
(porcelain empty, tree unchanged). Resting on the executor's testimony — that the green came
from the specific destination edit set described, as opposed to a weaker one.

The seam's architectural premises, each re-read by me at `ce362596`:

1. `game_state.rs:21896-21898` is `pub fn by_default_controller(&self) -> Option<PlayerId> { Some(self.controller) }` — **already `Option`-returning, and total.**
2. `derived_views.rs:2852-2865`'s `announcement_window_controller(..) -> Option<PlayerId>` is **total today**, because both limbs are: `.map_or_else(|| entry.by_default_controller(), |obj| Some(obj.controller))`.
3. `phase-ast/src/types/player.rs:31` declares `#[serde(transparent)] pub struct PlayerId(pub u8)`, so `Some(PlayerId(n))` and `PlayerId(n)` serialize to the identical JSON `n`. (The serde-source half is **borrowed**; the `transparent` consequence is a type fact, not a version fact.) **The `pub u8` is load-bearing in a second place: it bounds the present renderer's image to the decimal strings `"0"`–`"255"`, which is what makes R2-E's universal property finitely provable (§5.1).**
4. The bridge's own rustdoc conditions its deletion on *"once the last destination has widened"* — **presupposing** destinations widening before the deletion. The ordering destinations → bridge-deletion → field is the one the declaration itself describes.
5. `derived_views.rs:2811-2812` states the seam in so many words: *"When `StackEntryDisplay.controller` widens, this arm and the bridge both disappear."* It conditions the arm's disappearance on the **display field's** widening, not on `StackEntry.controller`'s.

**That is a green-tree seam, and it is the architectural payoff of phase 1's routing decision.**

The second seam follows: with the destinations already `Option`, widening the field forces only
the sites that read it *as a bare `PlayerId`*. **Stated as a derivation rule, not as a figure**
(§(zz.3)): `git grep -nE "(self|entry|top|stack_entry)\.controller\b" -- crates/engine/src/types/game_state.rs`
returns the declaring file's bare-field readers — at this base `by_default_controller`, the
representation bridge, the instrument reader, and `replace_controller`'s write, with the control
`…\.controllerZZ\b` returning no match and **exit 1, which agrees with the narrative**. After the
bridge's deletion one fewer; after the instrument's, one fewer again. Outside the declaring file
the field's widening forces only the instrument reader's three callers (`planner/mod.rs:3208`,
`tactical_gate.rs:8443`, `:8659` — exactly E6's armed register, re-measured and agreeing).

The third seam is the one T2 was measuring: the behavioural proof of the narrowing vocabulary
needs a controllerless entry, so it cannot precede the field's widening, and Entry 236 §C.3
identifies it as the review surface. Isolating it is the point of the split.

**Candidate split points considered and rejected, carried so no reader re-derives them:**

- *Split by crate.* Rejected: the destinations' widening is one compiler-forced cascade; cutting it by crate leaves the engine side green and every downstream crate red at the seam.
- *Split the field's widening from the constructor.* Rejected: widening the field without `StackEntry::combat_damage` makes `None` representable with no producer — a type whose `None` arm no test can reach — and the charter's own iff warrant (*"the only way to produce `None`"*) is what makes "absent ⇒ combat damage" type-level.
- *Split the vocabulary legs per term* (seven sub-phases). Rejected: six of seven legs land in the same four production files' inline test modules, so per-term sub-phases would share every path and multiply pipelines without separating review surface (`:3101-3103`, `phase-charter-rationale` §R0).
- *Put the frontend in its own sub-phase.* **Rejected, and the ground is revision 3's, because revision 2's ground was falsified by B-A.** Revision 2 argued the component's badge guard "is what makes the mirror's `null` renderable." That is false in 3-i: no `null` reaches any mirror in 3-i, because `by_default_controller` and `announcement_window_controller` are total. The surviving ground is R2 in §4.1: a frontend sub-phase would separate a mirror's consumer from the sub-phase in which the value it reads can first take the new shape.

---

## §4. THE ORDERED PHASE LIST

| # | phase | base | goal in one line |
|---|---|---|---|
| 1 | **phase 1** | — | ACCEPTED, immutable |
| 2 | **phase 2** | `c745810c1` | ACCEPTED, immutable |
| 3 | **phase 3-i** — *represent absence at every destination* | **`ce36259618e94c4dd6854ae3c524b073585140cd`** (= `PHASE_3_BASE`, tree `d3345d6d…`) | widen the three declared destination types, decide the four rendered-absence spellings **and the two serde absence shapes**, carry the display mirror, delete the bridge **and adjudicate its six occupancy kinds**; **the field is untouched, no wire byte moves, and the one admission that does change is named rather than closed (§5.1/D-FENCE-ADMIT)** |
| 4 | **phase 3-ii** — *make absence representable* | phase 3-i's accepted candidate | widen `StackEntry.controller`, land `StackEntry::combat_damage`, widen the **wire** mirror and repair its two TS consumers, retire the instrument reader **and correct the four prose claims whose referent it takes with it**, settle the CR 608.2h delegation question, land claims 1/2/6/7 |
| 5 | **phase 3-iii** — *prove the narrowing vocabulary* | phase 3-ii's accepted candidate | land the behavioural leg for every term in phase 1's vocabulary, now constructible |
| 6 | **phase 4** | phase 3-iii's accepted candidate | unchanged scope; close the admission holes **including the fence's restore admission (§5.1)** and perform Bump #1 |

**Naming is load-bearing and was chosen by measurement.** The census arm `term_3_head_defects`
requires the literal token in `if !head.contains("phase 3")` (verified at
`stack_entry_controller_classification_census.rs:3518`). The strings `phase 3-i`, `phase 3-ii`,
`phase 3-iii` each **contain** the substring `phase 3`, so every term-3 tag's tense correction
stays green under the split. `3b`/`3c`/`3d` are **refused** — already taken by the parent
charter's deferral targets.

### 4.1 THE ATTRIBUTION RULE FOR MIRRORS AND CONSUMERS — re-labelled (R2-D), rule unchanged

B-A and B-B are one defect: revision 2 had **no stated rule** for which sub-phase owns a
translation mirror or a mirror's consumer, so it placed one mirror by analogy and lost the
other in silence. Revision 3 stated the rule and applied it uniformly. **Round 2 found R1's
outcome right and its *derivation* wrong; revision 4 accepted that in full and round 3
confirmed the repair rests on a true ground: R1 is my decision, the rule is kept verbatim, and
every figure it moved stays.**

> **R1 — A translation mirror lands in the sub-phase that re-types its authored source.**
> **This is the planner's rule, not the charter's — the label R2-D corrected.** Revision 3
> derived it from the counting rule's grouping clause (*"committed generated artifacts and
> translation mirrors grouped with their authored source"*, round 13 `:2954`, verbatim). That
> derivation is **withdrawn.** Verified: `:2956-2957` immediately adds *"**No run in this
> charter carries a committed generated artifact or an i18n mirror** (phase 3's claim 4 keeps
> it that way), so no grouping reduces any count"*, and both copies of this project's own
> rendering of the rule say *"same-basename translation mirrors group with the authored file
> (the `en` locale counts…)"* — so **"translation mirror" denotes a LOCALE mirror** (§1, with
> both copies named per §0.1). The clause has no subject here, and revision 3 itself declined
> to group `types.ts` wherever it counted (§5.6, §8). **R1's own warrant is therefore
> coherence, not authority: a hand-written mirror that exists only to translate one Rust
> declaration has no independent review surface, so attributing it away from the sub-phase that
> re-types its source would put an unforced, untestable edit in one phase and its only reason
> in another** — which is M-A's lesson, which is why I apply it here too.
>
> **R2 — A mirror's consumer lands in the sub-phase in which the value it reads can first
> take the new shape.** (Derived from the green-tree requirement: a consumer repaired early
> is unforced and untestable; a consumer repaired late is a red tree at the seam. **Round 2
> re-derived this and found it sound; it is carried as a derivation.**)

Applied, with the mirror layer **enumerated and closed** rather than argued:

| Rust type phase 3 re-types | TS mirror | widened in | mirror edit lands |
|---|---|---|---|
| `StackEntryDisplay.controller` (`derived_views.rs:133-134`) | `types.ts:2312` `controller?: PlayerId` | 3-i | **3-i** (R1) — and the edit's *shape* is contingent; see §5.1/D-SERDE-SHAPE |
| `StackEntry.controller` (`game_state.rs`) | `types.ts:2248` `controller: PlayerId` | 3-ii | **3-ii** (R1) |
| `StackResolutionEntryFence.controller` (`game_state.rs:21353`) | **none** — measured absent | 3-i | n/a |
| `ResolvedStackPushReplayInvariantError::UnknownController(PlayerId)` (`resolved_commands.rs:1401`) | **none** — measured absent | 3-i | n/a |

**Mirror-layer closure, by the member-keyed reverse sweep, which ROUND 3 RE-RAN (10 of 10).**
Revision 3's command was keyed on the **Rust** type name
(`git grep -n "interface <T>" -- types.ts`), so it could not catch a hand-written mirror under
a different TS name — B-A's exact drift class. The published command is the member-keyed one:

```sh
awk '/^export (interface|type) /{iface=$3}
     /^[ \t]+controller\??[ \t]*:/{gsub(/^[ \t]+/,""); print iface "  ->  " $0}' \
  client/src/adapter/types.ts
```

→ **exactly 10 declarations, enumerated by enclosing interface:** `MeldSelection`,
`ResolutionCastFacePolicy`, `GameObject`, **`StackEntry`** (`controller: PlayerId`),
**`StackEntryDisplay`** (`controller?: PlayerId`), `WaitingFor`, `ResidualPermanent`,
`EpicEffect`, `GameState`, `TransientContinuousEffect`. **Round 3 ran it and matched this list
member-for-member.** Of the four Rust types phase 3 re-types, **exactly two have a hand-written
TS mirror carrying a `controller` member**, and they are `StackEntry` and `StackEntryDisplay`.
`git grep -n "StackResolutionEntryFence\|ResolvedStackPushReplayInvariantError\|UnknownController" -- client crates/engine-wasm`
**returns nothing at all** (exit 1), so the fence and the error variant provably have no mirror
and no client consumer of any kind. **"Provably none" is verified on 10 of 10 by two
independent runs.**

An audit note on the command, because a command carried as a closure must say what it cannot
see: a first run anchored at `^  controller` returned **8**, missing `WaitingFor` and
`GameState` whose declarations are nested more deeply. The published form uses `^[ \t]+` and
returns 10. **Indentation sensitivity is this command's failure mode; the control is that its
result must equal the count from
`git grep -c "controller\??:" -- client/src/adapter/types.ts` restricted to those lines.**

Consumers, by R2 — `liveController` cannot be `null` until **3-ii**, because
`StackEntry.tsx:210` is `const liveController = details?.controller ?? entry.controller;` and
`??` absorbs `null` exactly as it absorbs `undefined`, so in 3-i the display mirror totals to
the non-null wire seat:

| consumer | forced by | lands |
|---|---|---|
| `client/src/components/animation/cardVfx/cardFlightSpecs.ts:101` (`casterId: entry.controller`, `casterId: PlayerId` declared `:83`, `entry: StackEntry \| undefined` from `client/src/animation/damageCause.ts:29`) | **`tsc`**, under `"strict": true` | **3-ii** |
| `client/src/components/stack/StackEntry.tsx:212` / `:215-218` (the two `=== playerId` comparisons) | the §2.1 fail-open going **live** | **3-ii** |

**Both paths are given in full, because they sit in different trees and one of them was
mis-sited (minor 4).** `cardFlightSpecs.ts` is under `client/src/components/animation/cardVfx/`;
**`damageCause.ts` is NOT — it is `client/src/animation/damageCause.ts`** (`git ls-files` →
`client/src/animation/damageCause.ts` and its `__tests__/damageCause.test.ts`; nothing named
`damageCause` exists under `cardVfx/`). Revision 4 cited it as a bare basename beside
`cardVfx/` siblings, which invites the wrong inference; **every client path in this revision is
written from `client/` down.**

**The two `StackEntryDisplay` consumers round 2's sweep did not name, dispositioned so the next
sweep does not re-discover them, with the constructor of every token now read rather than
assumed (minor 3).**
`git grep -lI "StackEntryDisplay" -- client crates/engine-wasm` returns **seven** files, not
the five round 2 listed: it also returns
`client/src/components/stack/__tests__/StackDisplay.test.tsx` and
`client/src/components/zone/__tests__/VisualPackStackCommand.test.tsx`. Both carry three
`controller` tokens each. **Revision 4 called all six `buildStackEntry` fixtures; measured, two
are not** — keyed to the command, with each token's enclosing constructor read:

```sh
git grep -n "controller: 0" -- \
  client/src/components/stack/__tests__/StackDisplay.test.tsx \
  client/src/components/zone/__tests__/VisualPackStackCommand.test.tsx
```

| token | enclosing constructor | read at |
|---|---|---|
| `StackDisplay.test.tsx:120` | `buildStackEntry({ … })` | `:120` |
| `StackDisplay.test.tsx:125` | **`buildGameObject({ … })`** | opened `:124` |
| `StackDisplay.test.tsx:395` | `buildStackEntry({ … })` | `:395` |
| `VisualPackStackCommand.test.tsx:107` | `buildStackEntry({ … })` | opened `:104` |
| `VisualPackStackCommand.test.tsx:169` | `buildStackEntry({ … })` | opened `:166` |
| `VisualPackStackCommand.test.tsx:295` | **`buildGameObject({ … })`** | opened `:291` |

**So four are wire-`StackEntry` constructions and two are `GameObject` constructions — and the
conclusion STRENGTHENS rather than weakens.** `0` stays assignable under both
`PlayerId | undefined` and `PlayerId | null`, so the four `StackEntry` tokens are unforced in
either sub-phase; and `GameObject.controller` is **not widened by phase 3 at all**, so the two
`buildGameObject` tokens cannot be forced by any sub-phase. Both files are test files, excluded
from T2 outright. **Neither file is forced in either sub-phase, on a firmer ground than
revision 4 had.** Confirmed negative for `controller`: `StackDisplay.tsx` and
`StackTargetArcs.tsx` consume `StackEntryDisplay` and carry **zero** `controller` tokens;
`client/src/network/protocol.ts` carries two, both inside a `/* */` version-history block
(`:239`, `:520`).
---

## §5. PHASE 3-i — "Represent absence at every destination"

### 1. Goal

Make every representation destination that consumes the by-default controller express absence,
sourced from the already-`Option` accessor, and delete the bare bridge
`controller_for_unwidened_representation` by its own declared admissible repair, **adjudicating
each of its occupancy kinds explicitly rather than by a count (§2.2's table).**

> **`StackEntry.controller` is not touched, and no SERIALIZED BYTE MOVES: every value this
> sub-phase can produce is `Some(_)`, because both accessors are total (§3 premises 1–2), and
> `#[serde(transparent)] PlayerId` renders `Some(PlayerId(n))` as the identical `n`. On the
> DECODE side one admission DOES widen, at exactly one surface, and it is named rather than
> assumed away: see D-FENCE-ADMIT below. No behaviour changes on any board this sub-phase can
> construct; the behavioural consequence of the widened admission first becomes reachable in
> 3-ii and its gate is phase 4's.**

**That Goal sentence is a correction, and R3-A is right that revision 4's was false as
written.** Revision 4 read *"No value becomes `None`. No behaviour changes and no wire byte
moves."* The serialize half is true and provable (V-C1). **The decode half was not measured,
and it is false at the fence** — the sibling field to the one D-SERDE-SHAPE was found on, with
the same test unapplied. §16's headline claim is that every closure term in this document is a
command or an enumeration; a bare *"no behaviour changes"* is neither, so it is replaced above
by a scoped statement with its exception named and attributed.

**Restated for M-C, because "widen the seven destinations" is false at four of them.** Measured:
only **three** of the seven have a declared type to widen — `StackEntryDisplay.controller`
(`derived_views.rs:133-134`, which also carries the live `#[serde(default)]` B4 names),
`StackResolutionEntryFence.controller` (field `:21353`, site `:21505`), and `UnknownController`'s
payload (`resolved_commands.rs:1401`, site `stack.rs:456`). The other four are **not fields**,
and each needs a *rendered-absence spelling decision* that no document in the governing set
makes:

| destination | shape | the decision 3-i owes, and its binding constraint |
|---|---|---|
| `scenario.rs:4584` | `.0` inside a `format!` arg | a rendered spelling in **snapshot vocabulary**. Constraint, universally quantified in the site's own tag: must be **distinguishable from every seat spelling**, since the snapshot is the test-facing render |
| `phase-llm/src/game_decision.rs:181` | `.0` inside a `format!` arg | a rendered spelling inside an **LLM decision fingerprint**. Constraint, and it is the sharpest of the four: the absent spelling **must not collide with any present spelling**, or two different boards share one memo value. V-T3-LLM pins only the present arm's byte-identity |
| `phase-llm/src/render/game.rs:160` | argument of `seat_label(player: PlayerId, viewer: PlayerId) -> String` (`:86`) | the signature **does not widen**. Measured: 14 occurrences in that file, and the other 13 pass `state.active_player`, `state.priority_player`, `player.id`, `trigger.controller`, `AttackTarget::Player(..)`, `object.owner` — none of them `Option`. **The `Option` is consumed at the call site**, and the absent spelling is chosen there |
| `manabrew-compat/src/lib.rs:3598` | `encode_player_id(..)` into a **foreign** `String` (`StackObjectDto`; `git grep "struct StackObjectDto" -- crates client` exits 1) | **`""`**, per §10/B-C. Warranted, not invented: see below |

**The manabrew encoding is warranted rather than argued (B-C), and round 2 re-verified both
halves.** Three lines below the destination, `crates/manabrew-compat/src/lib.rs:3602-3605` is
already
`owner_id: source.map(|object| encode_player_id(object.owner)).unwrap_or_default()` under the
in-code comment *"A source outside the viewer's state leaves it **empty**, which is
**upstream's own default for the field**."* So `""` is the foreign schema's **documented
absence spelling, already in use in this very struct literal, and it is not a seat.** The
destination's own comment at `:3596-3598` says phase 3 *"owns choosing the encoding this
protocol's own schema already uses for an unanswerable id field"* — and the sibling field
answers it.

**A FIFTH destination-side decision, which is the taxonomy's own missing cell (minor 1).**
Revision 4's taxonomy split the seven into *"three with a declared type to widen"* and *"four
needing a rendered-absence spelling decision"*, as though the two sets were disjoint.
**`UnknownController` is in BOTH.** Its payload is a declared type (widened above) **and** its
`#[error]` template renders that payload:

- `resolved_commands.rs:1403-1404` is
  `#[error("stack-push command references an unknown controller {0:?}")] UnknownController(PlayerId)`
  — read verbatim. So widening the payload changes the diagnostic's **text**, from
  `PlayerId(99)` to `Some(PlayerId(99))` on the present arm and to `None` on the absent one.
- **The decision is already made by the site's own tag and needs no invention**, which is why
  this is one sentence and not a sixth decision row: `stack.rs:449-454`'s term-3 tag requires a
  *"DIAGNOSTIC that must SHOW absence rather than decide with it — it reports WHICH seat the
  replay could not seat, so inventing one misreports the unknown player."* The derived
  `{0:?}` render of `Option<PlayerId>` **satisfies that requirement on both arms** (`None`
  shows absence; `Some(PlayerId(99))` shows the seat). **3-i adopts the derived render and
  states that it did**, rather than leaving a changed diagnostic string unremarked.
- **No serde boundary is crossed by this change**, and that is now measured rather than
  assumed: `ResolvedStackPushReplayInvariantError` derives exactly
  `Debug, Clone, PartialEq, Eq, thiserror::Error` (`resolved_commands.rs:1393-1394`, read) —
  **no `Serialize`, no `Deserialize`** — and the type is absent from `client/` and
  `crates/engine-wasm` entirely (§4.1's negative sweep). **So this destination's widening has
  no wire, mirror or decode consequence of any kind.** R3-A asked for this sentence; it is
  here, with its command.

#### D-ABSENT-PROPERTY — the two universal constraints are discharged by a PROPERTY, not a pair (R2-E), with the predicate restated as the property itself (minor 2)

**Round 2 is right that revision 3's prescription was narrower than the constraint it
discharges, and the repair needs no build.** The constraint on the fingerprint is universal
(*"must not collide with **any** present spelling"*); revision 3 prescribed asserting
*"against **a** present-controller fingerprint on the same board"*. One pair does not establish
a property over the present renderer's image. `scenario.rs:4584` carries the same universal
shape (*"distinguishable from every seat spelling"*) and revision 3 left it unprescribed.

**The image is finite, closed and measured, which makes the property provable in one
assertion.** `PlayerId` is `#[serde(transparent)] pub struct PlayerId(pub u8)`
(`phase-ast/src/types/player.rs:31`, verified). Both destinations render the present arm as
`.0` inside a `format!`, i.e. `u8::to_string()`, **whose image is exactly the decimal strings
`"0"`–`"255"` — a set of ASCII digits and nothing else.** So:

> **THE PROPERTY: the absent spelling at `scenario.rs:4584` and at `game_decision.rs:181` must
> not be an element of `u8::to_string()`'s image — witnessed, for any candidate containing a
> character that is not an ASCII digit, by that character.** That is a property over all 256
> members of the present arm's image without enumerating any; for a candidate carrying a
> non-digit it is checkable by `chars().any(|c| !c.is_ascii_digit())` in the same assertion
> that pins the spelling.

**Revision 4 stated this as the `must` and that was a strictness error (minor 2): the non-digit
character is a SUFFICIENT witness, not a NECESSARY condition, and stating it as the requirement
forbids a spelling the sibling destination already uses.** `""` contains no character at all,
so it fails *"must contain at least one non-ASCII-digit character"* — yet `""` is **not** an
element of `u8::to_string()`'s image (every member has length ≥ 1), so it is non-colliding, and
it is **exactly the spelling B-C warrants at `manabrew-compat/src/lib.rs`.** Revision 4's own
two decisions were therefore in tension and nothing in the document said so. **Restated as
above, the property is the requirement and the non-digit character is the cheap witness for it;
`""` satisfies the property by emptiness.** Soundness re-verified: `PlayerId(pub u8)` at
`phase-ast/src/types/player.rs:31`, and both sites render `.0` inside a `format!`
(`scenario.rs:4584`; `game_decision.rs:181`, the latter as the final `:ctrl={}` field), so
non-membership in the digit-string image does entail non-collision over all 256.

**Both rows therefore carry the property, not a fixture pair.** A paired positive is still
required (a present controller on the same board renders its digits), but it is a reach guard,
not the proof. **The hazard is real and the chain was traced end to end:**
`information_fingerprint(state, contract) -> String` (`game_decision.rs:120`) pushes
`format!("stack:{}:src={}:ctrl={}", …, entry.controller_for_unwidened_representation().0)`
into `parts`, which terminates at `fingerprint_of` (`phase-llm/src/fingerprint.rs:17`);
`LlmDecisionMemory.last_pass_information: HashMap<PlayerId, String>` (`:237`) stores it; and
`standing_pass_available` (`:268`) ends `last_fp == &current_fp`, granting a pass **without
consulting the model** on fingerprint equality. **Round 2's precision correction is adopted:
the fingerprint is the memo's *value*, compared for equality — the map key is `PlayerId`.
"Cache key" was loose; the hazard is exactly as stated**, and a collision between an absent
and a present spelling grants a standing pass on a board the model never saw. Round 3 re-read
the whole chain and confirmed it.

#### D-SERDE-SHAPE — a decision 3-i owes that no prior revision named, and the struct answers it

3-i widens `StackEntryDisplay.controller` from `PlayerId` to `Option<PlayerId>`. The field
today is `#[serde(default)] pub controller: PlayerId` (`derived_views.rs:133-134`) —
**`default` only, no `skip_serializing_if`.** Carried forward unchanged onto an `Option`, that
spelling serializes `None` as **`null`**.

The mirror cannot hold it. `types.ts:2312` is `controller?: PlayerId`, which under
`"strict": true` is `PlayerId | undefined` — **not** `PlayerId | null`. **So the `null`
spelling silently breaks the display mirror, and nothing instruments it** (§2.1's root cause).
This is B-A's exact defect class, inside 3-i, on the one mirror revision 3 keeps there.

**The struct answers the question with its own art — and the member list is CORRECTED and keyed
to a command (R3-D).** Revision 4 wrote *"Every other `Option` field in `StackEntryDisplay`
carries `#[serde(default, skip_serializing_if = …)]` — measured: `printing`, `printed_ref`,
`ability_kind`, `ability_description`, `provenance`"*, and §14/N2 promoted it to *"all five"*.
**That hand-written list is wrong in both directions**: it **omits** `token_image_ref`, a
genuine `Option` field, and **includes** `printing`, which is not one. The replacement is the
command:

```sh
# CMD-OPT — every Option-BEARING field of StackEntryDisplay with its serde attribute.
awk '/^pub struct StackEntryDisplay \{/,/^\}/' crates/engine/src/game/derived_views.rs \
  | grep -B1 -E '^ *pub [a-z_]+: *(Option<|DisplayOnly<Option<)'
# count:
awk '/^pub struct StackEntryDisplay \{/,/^\}/' crates/engine/src/game/derived_views.rs \
  | grep -cE '^ *pub [a-z_]+: *(Option<|DisplayOnly<Option<)'
#   → 6 at ce362596
```

| member | declaration | attribute | conforms? |
|---|---|---|---|
| `token_image_ref` | `Option<TokenImageRef>` (`:97`) | `default, skip_serializing_if = "Option::is_none"` (`:96`) | ✅ |
| `printing` | `DisplayOnly<Option<SharedPrinting>>` (`:102`) | `default, skip_serializing_if = "DisplayOnly::is_none"` (`:101`) | ✅ |
| `printed_ref` | `Option<PrintedCardRef>` (`:106`) | `default, skip_serializing_if = "Option::is_none"` (`:105`) | ✅ |
| `ability_kind` | `Option<StackAbilityKindView>` (`:111`) | `default, skip_serializing_if = "Option::is_none"` (`:110`) | ✅ |
| `ability_description` | `Option<String>` (`:113`) | `default, skip_serializing_if = "Option::is_none"` (`:112`) | ✅ |
| `provenance` | `Option<SyntheticTriggerProvenance>` (`:127`) | `default, skip_serializing_if = "Option::is_none"` (`:126`) | ✅ |

**So the genuine `Option<T>` siblings are FIVE but not the five revision 4 named, and the
Option-BEARING set is SIX — and the convention is 6 of 6, which makes the recommendation
STRONGER than revision 4 claimed, not weaker.** Two controls, each a command, because *"the
only bare `default`"* is itself an enumeration:

```sh
# the bare `#[serde(default)]` is unique, and it sits on `controller`
awk '/^pub struct StackEntryDisplay \{/,/^\}/' crates/engine/src/game/derived_views.rs \
  | grep -cE '^ *#\[serde\(default\)\]$'            # → 1
awk '/^pub struct StackEntryDisplay \{/,/^\}/' crates/engine/src/game/derived_views.rs \
  | grep -A1 -E '^ *#\[serde\(default\)\]$'         # → #[serde(default)] / pub controller: PlayerId
```

`source_name` (`:95`) and `kind_label` (`:107`) carry **no serde attribute at all**, so
`controller`'s bare `default` is not the struct's house style for anything — it is a singleton,
and §13's `:2309-2311` rustdoc explains why it exists (a fallback for a *missing* value, not an
absent one). **The struct's uniform convention for an `Option`-bearing field is `default` +
`skip_serializing_if`; under it `None` serializes as an absent key, which
`controller?: PlayerId` already expresses correctly.**

**Measured, not borrowed:** that a bare `Option` without `skip_serializing_if` emits `null` in
this codebase is pinned by its own test prose —
`tests/integration/deterministic_game_state_serde.rs:2725` reads *"this assertion alone reds
with `"active_player_req": null`"*. No serde source needed.

**The decision 3-i owes, with its binding constraint, in D-SERDE's alternatives-and-rejections
form:** adopt `#[serde(default, skip_serializing_if = "Option::is_none")]` (conforming,
mirror-preserving, V-C1 byte-identity trivially intact because `Some(PlayerId(n))` → `n` under
`transparent`), or keep bare `#[serde(default)]` and widen the mirror to
`controller?: PlayerId | null`. **My recommendation, labelled as a recommendation and warranted
from existing art rather than invented: the former**, on the same ground as B-C's `""` — the
surrounding declaration already answers it, 6 of 6. **This subsumes B4** (which asked only
*retain-or-remove the redundant `#[serde(default)]`*): the real decision is the absence-shape
**pair**, and the mirror's shape follows from it. **Round 3 ruled on the altitude question and
ruled that D-SERDE-SHAPE belongs in the charter** — because the alternative branch changes the
*mirror's type*, which is R1's subject and therefore a cross-sub-phase attribution question,
and because it is the only branch under which 3-i's *"no wire byte moves / the mirror stays
correct"* claims hold without a mirror type edit. **B4 is genuinely subsumed.**

**T2 consequence, stated rather than buried: none.** Under either branch
`client/src/adapter/types.ts` stays in 3-i's scope — under the conforming branch the mirror's
*type* needs no change but its rustdoc does, because `:2309-2311`'s stated reason for the
optionality (*"optional because `PlayerId::default()` is a real seat rather than a sentinel, so
a missing value must fall back to `entry.controller`, not seat 0"*) becomes the **wrong
reason**: after the widening it is optional because the engine can answer *no controller*. A
doc-only edit is still an edit to the path under reading X. **T2(3-i) = 9 either way.**

#### D-FENCE-ADMIT — the SIBLING field's absence shape, and the decode admission it widens (R3-A, blocking)

**This is the decision D-SERDE-SHAPE's own test finds when applied to the sibling field, and
revision 4 did not apply it. R3-A is sustained.** 3-i widens
`StackResolutionEntryFence.controller` from `PlayerId` to `Option<PlayerId>`. Five
measurements, each read by me at `ce362596`:

1. **The field carries NO serde attribute.** `#[serde(remote = "Self")]` at `:21349`,
   `pub controller: PlayerId` at `:21353` — and neither `entry_id`, `source_id`, `controller`
   nor `provenance` carries one (read; the only attributed fields are `target_pins` and
   `legacy_selected_target_incarnations`). **So today a persisted payload missing `controller`
   is a DECODE ERROR** — `missing_field("controller")` from the derived impl.
2. **After the widening it is admitted as `None`**, pinned by this repository's own prose at
   `deterministic_game_state_serde.rs:2732`, verbatim: *"serde resolves a missing `Option<T>` to
   `None` regardless"* — **two lines below the `null` pin D-SERDE-SHAPE already cites**, which
   is what makes "unapplied to the sibling" the right description of the omission.
3. **The fence's own `Deserialize` does NOT re-check presence, so nothing else refuses.** Read
   at `:21417-21425`: it delegates to the derived `StackResolutionEntryFence::deserialize` and
   then calls `normalize_decoded_target_pins()`, whose subject is the **pin** list alone. **The
   refusal of a missing `controller` is serde's required-field error and nothing else, so the
   widening removes it outright.**
4. **It decodes on the UNTRUSTED arm.** `impl Deserialize for PersistedGameState`
   (`:16625-16642`, read) deserializes to a `serde_json::Value`, and when no `state` key is
   present dispatches to `decode_persisted_resolution_state` → `Self::Raw`;
   `StackResolutionSession.entries: Vec<StackResolutionEntryFence>` (`:21571`) rides in it. The
   fence's file treats decode refusal as load-bearing on this surface: its tests assert refusal
   of **ambiguous** and **forged** payloads (`:47776-47788`, read — `ambiguous.contains("legacy")`
   and `identity.contains("different object")`).
5. **NO existing test pins the required-`controller` refusal**, asked as an absence rather than
   read off a histogram: `git grep -n 'remove("controller")\|\["controller"\]' -- crates/engine`
   returns two hits, both in `zones.rs` (`:7630`, `:7665`) and both about a **zone-change
   journal record**, not a fence (read: `accepts_with_record_edit(&live, &["controller"], P1)`
   under the assertion message *"an edit of a field the validator does not read is accepted"*).
   **So the loosening is silent — no suite goes red on it.** That is exactly why it needs a row
   rather than a note.

**What the struct does NOT do, and this is why 3-i gets a decision rather than a recommendation
here:** the fence has **no sibling `Option<T>` field at all**, so unlike `StackEntryDisplay` it
supplies no convention to copy. Asked as an absence with a paired positive, per §2.2's rule
that a histogram cannot report a zero:

```sh
# CMD-FENCE-OPT — does the fence carry any bare Option field to supply a convention?
awk '/^pub struct StackResolutionEntryFence \{/,/^\}/' crates/engine/src/types/game_state.rs \
  | grep -cE '^ *pub [a-z_]+: *Option<'        # → 0
# PAIRED POSITIVE — the instrument fires at all:
awk '/^pub struct StackResolutionEntryFence \{/,/^\}/' crates/engine/src/types/game_state.rs \
  | grep -cE '^ *pub [a-z_]+:'                 # → 7
```

**The decision row, with its alternatives and the one thing 3-i may NOT do:**

| alternative | wire shape | decode admission | assessment |
|---|---|---|---|
| **(α) bare `Option<PlayerId>`, no attribute added** | `Some(n)` → `n`; `None` → `null` | a payload **missing** `controller` is admitted as `None` | the default-by-omission. **Widens an untrusted-arm admission with no statement anywhere** — the shape R3-A blocks on |
| **(β) `#[serde(default, skip_serializing_if = "Option::is_none")]`** | `Some(n)` → `n`; `None` → **absent key** | same as (α): missing ⇒ `None` | consistent with D-SERDE-SHAPE's branch for the display field, and it makes `None` and "missing" the *same* payload — which is a **reason against** it here, because the fence's job is identity proof |
| **(γ) `Option<PlayerId>` plus an explicit presence check inside the existing normalizing `Deserialize`** | as (α) or (β) | **missing is still refused; `null` decodes to `None`** | preserves today's admission exactly, in the impl that already exists for exactly this kind of normalization, at the cost of one arm in a function 3-i does not otherwise touch |

> **3-i's obligation: choose among α / β / γ **in its plan**, state the choice with its
> argument, and assert it. Silence is a defect, and (α) chosen *by omission* is the defect
> R3-A names.** The charter does **not** pre-empt the choice, and the reason it does not is
> stated rather than implied: unlike D-SERDE-SHAPE, **the struct supplies no convention**
> (CMD-FENCE-OPT → 0 of 7), so there is no existing art to warrant a charter-altitude
> recommendation, and the question is a replay-**authorization** question rather than a
> presentation one. **My own view, labelled as a view and not as the decision: (γ)**, because
> the fence's whole purpose per its rustdoc is *"to prove that a later stack entry is the same
> entry authorized when a resolution session began"*, and an identity proof should not acquire
> a new admissible shape as a side effect of a representation widening.

**The behavioural consequence is latent in 3-i and first reachable in 3-ii — derived by
reading, and it is why this is a decision row rather than a blocking rescope.** `capture`
builds the fence's controller from `entry.controller_for_unwidened_representation()`
(`game_state.rs:21505`), which 3-i re-points at the **total** `by_default_controller()`
(§3 premise 1). **So in 3-i no legitimately captured fence holds `None`**, and a forged payload
decoding to `controller: None` therefore matches no capture under the fence's derived `PartialEq`
— the admission widens with no board on which it can be exploited. **In 3-ii, `StackEntry.controller`
widens and `capture` can produce `None` for a combat-damage entry**, at which point a payload
omitting `controller` can impersonate one. **3-ii's plan must therefore read this row**, and
**the enforcing gate is phase 4's** — §5.4 already defers *"the replay and restore admission
gates"* there, and round 13's phase-4 restore row is written for precisely this shape (*"a raw
serialized payload with the controller key deleted … refused by the chokepoint's own refusal and
not by the deserializer"*). **Phase 4 inherits a narrowed question, not a new one**: §11 item 3
already notes that phase 4's restore row has no subject if phase 3 measures the key stayed
required, and D-FENCE-ADMIT is the measurement that answers it for the fence. **T2 impact: none
—** `game_state.rs` is path #1 of 3-i's nine and `derived_views.rs` is #2.

### 2. Scope-path hints (literal paths, no globs)

Production:
- `crates/engine/src/types/game_state.rs` — the fence's `controller` field (`#[serde(remote = "Self")]` at `:21349`, field at `:21353`, **no serde attribute**, no mirror struct — verified) and **its absence shape and decode admission (D-FENCE-ADMIT)**; `StackResolutionEntryFence::capture`; the bridge's deletion; its two inline-test callers; **its two rustdoc cross-references at `:22026`/`:22043`; the three name-free `term-3 bridge` references at `:59602`/`:59613`/`:59638`; and the term-3 tag at `:21501-21502` whose arrow-target type spelling this sub-phase falsifies (§17/R3-E)**
- `crates/engine/src/game/derived_views.rs` — `StackEntryDisplay.controller`, its serde absence shape (D-SERDE-SHAPE) and the projection; `announcement_window_controller`'s body **unchanged**
- `crates/engine/src/game/scenario.rs` — the scenario render (rendered-absence spelling, D-ABSENT-PROPERTY)
- `crates/engine/src/game/stack.rs` — the replay-invariant error's payload site, **and the term-3 tag at `:450-451` whose arrow-target type spelling this sub-phase falsifies (§17/R3-E)**
- `crates/engine/src/types/resolved_commands.rs` — `UnknownController`'s payload type **and the `#[error]` template that renders it (minor 1)**
- `crates/manabrew-compat/src/lib.rs` — the pinned-protocol encode (`""`)
- `crates/phase-llm/src/render/game.rs` — the `seat_label` call site
- `crates/phase-llm/src/game_decision.rs` — the decision fingerprint (D-ABSENT-PROPERTY)
- `client/src/adapter/types.ts` — the **display** mirror only (`:2312` and its `:2309-2311` rustdoc), per R1 and D-SERDE-SHAPE

Test (excluded from T2 outright by the counting rule, listed because they are real edits):
- `crates/engine/tests/integration/cr733_resolved_stack_push.rs`, `.../spell_controller_is_derived.rs`, `.../combat_damage_stack_object.rs`, `.../fantastic_four_bounded_loop.rs`, `.../stack_entry_controller_classification_census.rs`

**Moved out of 3-i by R2, and this is a change from revision 2:**
`client/src/components/stack/StackEntry.tsx` and
`client/src/components/stack/__tests__/` → **3-ii**. See §10/B-A and §8's sensitivity table.

**Measured and NOT in scope, recorded so the next sweep does not re-discover them (§4.1):**
`client/src/components/stack/StackDisplay.tsx`, `client/src/components/stack/StackTargetArcs.tsx`
(zero `controller` tokens), `client/src/network/protocol.ts` (version-history comment only, and
phase 4's by §5.4), `client/src/components/stack/__tests__/StackDisplay.test.tsx` and
`client/src/components/zone/__tests__/VisualPackStackCommand.test.tsx` (four wire-`StackEntry`
and **two `buildGameObject`** fixtures with `controller: 0`, assignable or untouched under both
widenings, and test files besides — §4.1's constructor table).

### 3. Verification plan

| row | what it proves | status |
|---|---|---|
| **V-C1** | wire identity (claim 1) for the **destination** surfaces: `StackEntryDisplay` and the fence serialize byte-identically for every present controller, asserted against a **literal** expected value, never a re-serialization. **Scope stated, because R3-A found the Goal overclaiming on the half this row does not cover: V-C1 is SERIALIZE-SIDE ONLY.** The decode side is V-FENCE-ADMIT's | lands here |
| **V-FENCE-ADMIT** | **new, this revision (R3-A).** D-FENCE-ADMIT is decided among α/β/γ, recorded with its alternatives, and asserted: a fence payload **missing** `controller` meets the chosen admission (refused under γ; admitted as `None` under α/β), with the **paired positive** that a well-formed fence payload still decodes and still compares equal to its capture, and with the two existing refusal legs (`:47776-47788`'s ambiguous and forged payloads) asserted **unchanged**. Also records that no existing test pinned the old refusal, so the row is the first pin on this admission | lands here |
| **V-C3** | the seat-colour hook already degrades (claim 3). **Measured by reading, as the charter prescribes:** `client/src/hooks/useSeatColor.ts:18-22` — `getSeatColor(playerId: PlayerId \| null \| undefined, …)` opens `if (playerId == null) return NEUTRAL;`. Re-verified by round 3. The scope does **not** extend by the hook | lands here, satisfied |
| **V-C4** | no new i18n key (claim 4): `client/src/i18n/__tests__/localeParity.test.ts` stays green with **zero** locale edits | lands here |
| **V-C5** | the pinned-protocol encode shows absence, never a seat (claim 5) — the encoded value is **`""`** with the §5.1 warrant recorded, and a paired positive on the same stack encoding a present seat. **`""` satisfies D-ABSENT-PROPERTY by emptiness** (minor 2) | lands here |
| **V-ABSENT-SPELL** | all four rendered-absence spellings are **declared with their rationale and their binding constraint**, in D-SERDE's alternatives-and-rejections form. The two universally-quantified constraints — `scenario.rs:4584`'s *"distinguishable from every seat spelling"* and `game_decision.rs:181`'s *"must not collide with any present spelling"* — are discharged by **D-ABSENT-PROPERTY**'s single property (the absent spelling is not an element of `u8::to_string()`'s image), **not** by one fixture pair. Paired positive: a present controller on the same board renders its digits | lands here (the declarations + the property); each spelling's **behavioural** assertion `DEFERRED(phase 3-ii)`, because no `None` is producible here |
| **V-SERDE-SHAPE** | D-SERDE-SHAPE is decided and recorded with its alternatives: the absence shape is stated, the mirror's shape is derived from it rather than chosen independently, and the decode consequence is stated as **type-caused** (§9/B4, subsumed). **Reach guard:** a present controller still serializes as the bare literal `n`. **Audit leg added this revision:** the recommendation's warrant is the struct's convention, so the row asserts that convention by **CMD-OPT** (6 of 6 Option-bearing fields carrying `default` + a `skip_serializing_if`) rather than by a transcribed member list (§17/R3-D) | lands here |
| **V-T3-LLM** | seat label and fingerprint: the present-controller fingerprint is **byte-identical** to the pre-change string, so no `LlmDecisionMemory` value moves. **Scope note:** since no `None` is producible in 3-i, byte-identity here is total and the fingerprint's real risk lands in 3-ii/3c | lands here (positive half); absent-arm behavioural assertion `DEFERRED(phase 3-ii)` |
| **V-RC** | the replay diagnostic's payload widens. **Mechanism (minor 2 of round 2):** `cr733_resolved_stack_push.rs:244-250` is a **pattern binding**, not a reported string — `Err(…::UnknownController(p)) if p == PlayerId(99)` inside a `matches!` — so the widening makes `p: Option<PlayerId>` and `p == PlayerId(99)` a **compile error**, repaired to `p == Some(PlayerId(99))`. **Extended this revision (minor 1):** the row also pins the **rendered** form, since `#[error("… unknown controller {0:?}")]` makes the diagnostic text change too, and records that the type crosses no serde boundary | lands here; the `UnknownController(None)` leg `DEFERRED(phase 3-ii)` |
| **V-DEST** | the bridge is gone from live code and its surviving occupancies are the declared ones. **See below. The old "returns nothing" criterion is WITHDRAWN as unsatisfiable**, and all three replacement commands were executed by me and re-executed by round 3 | lands here |
| **V-MIRROR-i** | the display mirror matches its authored source under D-SERDE-SHAPE's chosen branch, and §4.1's **member-keyed reverse sweep** returns no unnamed mirror for any type 3-i re-types. Paired positive: the sweep returns all 10 declarations at this base, including `StackEntryDisplay`'s | lands here |
| **V-CENSUS-i** | the census is green after 3-i's own in-scope census edits, and the **term-3 tag rewrite is green-bearing**: every rewritten tag retains all three tokens `term_3_head_defects` checks (`→`, `SHOW absence`, `phase 3`), measured at `:3507-3522`. **Extended this revision (§17/R3-E):** the obligation now also covers each rewritten tag's **arrow-target TYPE SPELLING**, because `stack.rs:450-451` and `game_state.rs:21501-21502` name `UnknownController(PlayerId)` and `StackResolutionEntryFence.controller: PlayerId` — spellings 3-i's own widening falsifies, and which the census's three-token check does **not** police. The two name-free term-3 tags at `game_state.rs:59613`/`:59638` remain members of the governed set | lands here |
| **V-R2F** | the frontend behavioural leg | **`DEFERRED(phase 3-ii)`** — **moved by B-B.** Untestable here: measured, `StackEntry.controller` is required `PlayerId`, so `Partial<StackEntry>` yields `controller?: PlayerId` = `PlayerId \| undefined`, **never `null`**, under `"strict": true` (`client/src/test/factories/gameStateFactory.ts:884-888` is `buildStackEntry(overrides: Partial<StackEntry>)`). And with `:210` left as-is the assertion would **fail**, not pass vacuously |
| **V-R2** | no seat attributed to a controllerless entry in `DerivedViews` | **`DEFERRED(phase 3-ii)`** — structurally impossible here |
| **the ~20 remaining row ids** | — | **each attributed to ONE landing phase, not a disjunction.** **`DEFERRED(phase 3-ii)`** — V-C2/V-C2-TEST, V-C6, V-C7, V-RT1/2/3, V-TR1/2/3, V-608, V-DM, V-PUSH (mechanism), V-MIRROR-ii, V-CENSUS-ii, **V-PROSE-ii** (new, §17/R3-E). **`DEFERRED(phase 3-iii)`** — V-R1, V-R1F, V-1a, V-1b-A, V-1b-B, V-2-BN, V-2-RH, V-RIDER-Q, V-RIDER-N, V-5K, V-5P-a/b/c, V-6-DISP, V-6-SET, V-WA, V-E, V-CENSUS-iii |

#### V-DEST, RESTATED — carried, and all three commands re-executed by round 3

**Revision 3's criterion was that `git grep -c "controller_for_unwidened_representation" -- crates client`
**returns nothing** after the deletion. That is unsatisfiable, and the phrasing "4 census string
constants" is what hid it.** Only two of the four census occupancies are constants, and two more
occupancies are in production. The criterion is replaced by three commands that run, over the
kinds §2.2 enumerates. **The two cases round 2 asked not to be collapsed are kept separate, and
they are separated by a stated principle rather than by a list:**

> **A bridge occupancy is 3-i's to EDIT iff it is a key or a claim applied to the live codebase**
> — a dead name in it is an orphan with no possible occupancy (M-A's and M10's warrant), or a
> statement whose referent the deletion removes.
> **It is 3-i's to LEAVE iff it is a synthetic plant fixture** — a `code()` string that is
> *input to an instrument*, which never asserted the named function exists, so the deletion
> falsifies nothing and removing it would delete a reach-guard whose hazard class survives.

**Round 3 executed all three commands and reports the edit/leave principle sorts every occupancy
it could find.** The table is unchanged from revision 4 except that `:84`'s companion count is
now also keyed to CMD-16:

| occupancy | kind | 3-i's act | warrant |
|---|---|---|---|
| census `:982` — the `READER_NEEDLES` literal | **live-codebase key** | **delete the needle** | M-A: after the deletion it is an orphan key that could only match a name that no longer exists. **Unforced, re-measured:** no census arm asserts a per-needle *live* occupancy — every `READER_NEEDLES` iteration (`:1344`, `:4702`, `:5532`, `:5670`, `:5679`) runs over synthetic `code()` fixtures |
| census `:808` — the `EXEMPT_DEFINING_MODULE` entry | **live-codebase key** | **delete the entry** | M10: an exemption naming a dead enclosing function is not a classification of a site, because there is no site. Unforced |
| census `:84` — the module `//!` identity roster | **live-codebase claim** | **drop one name from the roster; re-derive the companion count, or restate it as the identity the census says it wanted** | See the precision below |
| `game_state.rs:22026` — *"**NOT `controller_for_unwidened_representation`** (above), whose rustdoc declares its own caller set and its own deletion… The two rustdocs cross-reference so neither reads as the other's overflow"* | **live-codebase claim, in PRODUCTION** | **correct the dangling half** | The sentence states its own ground as a **mutual** cross-reference; 3-i breaks the mutuality and leaves `(above)` false in production for a whole sub-phase |
| `game_state.rs:22043` — *"the same force `controller_for_unwidened_representation` records as 'MEASURED: `E0308`'"* | **live-codebase claim, in PRODUCTION** | **relocate the measurement, do not delete it** | Same device as §9/M9: the citation's referent goes, the *measurement* is independently valuable and belongs in the instrument's own text. (Both `:22026` and `:22043` sit in the **instrument reader's** rustdoc, which **3-ii** deletes entire — so 3-i must **say** which it corrects and which it records as superseded, and must not consume either in silence) |
| census `:5587` — the paired-negative plant | **synthetic plant fixture** | **DELIBERATELY LEFT** | Three grounds, all measured. (a) Its argument is `code("        self.controller_for_unwidened_representation()\n")` — a string handed *to* `defining_module_occurrences`, not a reference to a live item. (b) The hazard it guards survives: it proves the defining-module key does not mistake a longer `controller*` identifier for the `.controller` field token, and `controller_for_unwidened_instrument` still exists in 3-i. (c) **Existing art two assertions above it**: `:5580` plants `victim_object.controller = PlayerId(0)`, which names no live site either. Deleting it removes a reach-guard for no gain |

**The precision on `:84`, which round 2 and the orchestrator's brief both stated one notch too
strongly.** Both say removing the exempt entry *"falsifies this identity."* **Measured, it does
not.** The claim is a set equation — *"the `self` hits are exactly the `EXEMPT_DEFINING_MODULE`
bodies"* — and 3-i shrinks **both** sides by one: the bridge's body is literally
`self.controller` (`game_state.rs:21974`, read), so deleting the function removes one
`self.controller` field-token hit, and deleting `:808` removes the matching exempt body.
**The equation still balances; what goes stale is the parenthetical roster**, which names four
and would name a deleted function, **and the companion measurement two lines above**
(`:80-82`: *"24 hits, `ability` ×4, `lki` ×4, `object` ×4, `self` ×4…"*), which becomes 23 and
`self` ×3. So the edit 3-i owes is narrow and exactly specifiable: **drop one roster name, and
carry the count's new value or restate it as the derivation the census says it wanted** — its
own ground at `:86-89` is *"**Stated as that IDENTITY rather than as a count**, deliberately:
the figure moved by one the moment phase 1 added a reader to the family, and the identity is
what the precision claim actually rests on."* **The census predicted this exact drift and then
carried the count anyway; 3-i should finish the job the comment started — and R3-B is the same
defect in this document, which is why §2.2's figure is now CMD-16 and not prose.** Note the
parallel structure, which is why this is a class and not a special case: the roster loses
`controller_for_unwidened_representation` in **3-i** and `controller_for_unwidened_instrument`
in **3-ii**, exactly as M10 splits the two exempt entries across the same two sub-phases.

**The three commands, each executed by me at this base AND re-executed by round 3:**

```sh
# (a) LIVE-CODE CLOSURE — must return NOTHING after 3-i.
git grep -c "controller_for_unwidened_representation" -- crates client \
  ':(exclude)crates/engine/tests'
#   PAIRED POSITIVE, measured at ce362596: 7 rows / 12 occurrences —
#   derived_views.rs:1  scenario.rs:1  stack.rs:1  game_state.rs:6
#   manabrew-compat/src/lib.rs:1  game_decision.rs:1  render/game.rs:1
#   (12 + the census's 4 = CMD-16's 16; the two figures are now reconciled)

# (b) KEY CLOSURE — must return NOTHING after 3-i. Keyed on the enclosing
#     constants by symbol, never by line.
awk '/^const READER_NEEDLES|^const EXEMPT_DEFINING_MODULE/,/^];|^\];/' \
  crates/engine/tests/integration/stack_entry_controller_classification_census.rs \
  | grep -n "controller_for_unwidened_representation"
#   PAIRED POSITIVE at this base: two hits, one per constant.

# (c) PLANT PRESERVATION — must return EXACTLY ONE, and this is a POSITIVE
#     criterion so a tidy-up deletion REDS.
git grep -c "controller_for_unwidened_representation" -- \
  crates/engine/tests/integration/stack_entry_controller_classification_census.rs
#   expected after 3-i: 1  (the :5587 plant)   at this base: 4
```

**(c) is the half that makes the decision auditable rather than merely stated.** Revision 3's
criterion would have been satisfied by deleting the plant; this one reds on it. A success
criterion that cannot distinguish "the orphan keys were retired" from "a reach-guard was
deleted" is the defect R2-A actually found, and a positive criterion is the fix.

**Interim verification for the deferred rows is structural, and the claim is the true one
(M-B).** Green tree; **the existing suites pass unchanged in verdict after 3-i's own in-scope
census edits land** — not "unchanged in verdict" simpliciter, which the seam probe refuted by
redding 4 census arms out of `28779 / 6 / 19` (`6 = 2 known card-data + 4 census`, §3). The
work is in bounds (§5.2 carries the census and §10/M-A warrants the needle narrowing), so the
repair is to the claim. Every new `None` arm carries an in-code statement that it is
unreachable at this phase and names `phase 3-ii`.

### 4. Deferral list

- `StackEntry.controller`'s own widening, `StackEntry::combat_damage`, claims 1 (the `StackEntry` half), 2, 6, 7 → **phase 3-ii**
- the **wire** mirror (`types.ts:2248`) and its two consumers (`client/src/components/animation/cardVfx/cardFlightSpecs.ts:101`, `client/src/components/stack/StackEntry.tsx:212`/`:215-218`), and **V-R2F** → **phase 3-ii** (R1/R2; §10/B-A, B-B)
- the four rendered-absence spellings' **behavioural** assertions → **phase 3-ii**
- the instrument reader's retirement, §(a)'s disposition, **the fate of the two rustdoc cross-references 3-i corrects or supersedes (V-DEST)**, and **the four prose claims whose referent the retirement removes — `census:858`, `census:914`, `planner/mod.rs:3050`, `planner/mod.rs:3112` (V-PROSE-ii, §17/R3-E)** → **phase 3-ii**
- **D-FENCE-ADMIT's behavioural consequence** — the first board on which a captured fence can hold `None` → **phase 3-ii**; **its enforcing restore-admission gate** → **phase 4**
- every behavioural leg requiring a controllerless entry (V-R2, V-R1, V-R1F, the seven vocabulary legs, V-WA) → **phase 3-ii / 3-iii** per §9 and §5.3's resolved row map
- the census's push-authority roster and the `EXEMPT_DEFINING_MODULE` occurrence-count arm → **phase 3-ii**
- `PROTOCOL_VERSION` and every protocol surface, **including both hand-maintained protocol-surface registries** (`protocol/baseline.json` and the `protocol/changes/` directory, and `client/src/network/protocol.ts`'s version-history block) → **phase 4** (§16/R2-G, §11 items 6–7). **Directory form, not a glob** (minor 4): revision 4 wrote `protocol/changes/*.json` in its prose, which is fine for a `grep` argument but is the one glob in the document; since §11 item 6 makes this a phase-4 **obligation**, the scope-entry form is the directory `protocol/changes/`, and the glob survives only inside the quoted command where it belongs
- the replay and restore admission gates; the write authority's kind exhaustiveness; parent-charter row 3 → **phase 4**
- the first production push, the 5-P roster's re-adjudication, a new manabrew unsupported-capability code → **3c**
- `cargo ai-gate` → **3d**
- `StackObjectClass` and the remaining 3b/3c/3d list → **not in this run**

### 5. Seam notes

- **`crates/engine/src/types/game_state.rs` is edited by 3-i, 3-ii and (for V-WA) 3-iii.** The single most contended path and the only one shared by all three. Edits are disjoint by region: 3-i touches the fence (field, absence shape, `capture`), deletes the bridge, and corrects the bridge's named and name-free prose referents; 3-ii touches the field, the two surviving accessor bodies, adds the constructor, and deletes the instrument reader's rustdoc entire; 3-iii adds an inline leg. **Each sub-phase's executor re-reads the file at its own base**, and all coordinates are carried by **symbol + enclosing function**, never by line (M8).
- `crates/engine/src/types/resolved_commands.rs` is also in **phase 4's** scope rule (a *new* error variant). 3-i's edit is a **payload widening of an existing variant** plus its `#[error]` template; phase 4's is a sibling addition. No conflict, and `/add-engine-variant` does not fire on 3-i — a payload widening is not a sibling addition, so the parameterization filter and the sibling-cluster smell have no subject.
- The surface held green across the seam is the **totality of the accessor**: `by_default_controller()` returns `Some(_)` unconditionally at this phase, so every destination's `None` arm is dead code. The strict-failure marker is an in-code `DEFERRED(phase 3-ii)` statement on each such arm, in the form the bridge's own rustdoc already uses. **No `expect`, no `unwrap`, no `unwrap_or`** — the census's `FORBIDDEN` arm (`[".unwrap_or(", ".unwrap_or_default(", ".unwrap_or_else("]`, verbatim at `:2477`) governs every reader line in the four walked roots.
- **The census prescription, corrected in revision 3 (B-C(a)) and re-verified by round 2 on true grounds.** The arm's ACTUAL test, at `:3270-3292` with the implementation at `:3049`/`:3134`/`:2982-3060`: `no_reader_line_totals_the_option_into_a_seat` builds `scanned = format!("{}{tail}", &half[reader_end..])` and reds if any `FORBIDDEN` token appears in it. **The window is the reader's CHAINED EXPRESSION, not its line** — it runs from the reader call forward through `reader_chained_tail` to the expression's own boundary, bounded by the enclosing `fn` body — **and it also reds when it cannot locate that boundary** (`:3289-3296`, *"THIS ARM ALSO REDS WHEN IT CANNOT SEE A CHAIN'S END"*), which is what converts it from fail-open to fail-closed. Revision 2's *"the reader's own line carries no forbidden token"* is **not that test**.
  **What 3-i's plan owes, and the existence proof that it is satisfiable:** a spelling that is green *and* non-evasive. Hoisting the same totaling one statement up is a way **around** the prohibition, not a way to satisfy it (`:3143`'s ground is that `unwrap_or(self_seat)` *"answers false BY ACCIDENT"*). A spelling that needs no evasion exists: an explicit `match` on the accessor with `Some(p) => encode_player_id(p)` and `None => String::new()` places **no `FORBIDDEN` token anywhere in the reader's chained expression**, and carries §5.1's `""` warrant on its face — **and `""` satisfies D-ABSENT-PROPERTY by emptiness, which is the minor-2 restatement's point of use.** **The limit of that proof, stated because round 2 named it as the one open question:** it is sound on the `FORBIDDEN`-token class and **unproven on the arm's second failure class**, the truncation case where the scan cannot locate the `match`'s expression boundary — and §7.4 defers `expression_end`'s literal-blindness out of this run. The settler is named in §14 and **is not required to accept this revision**; round 3 confirms none of its findings turns on it. If 3-i concludes no non-evasive spelling is green, the correct route is an **additive census declaration** that this destination's `""` is a non-seat encoding — under F5's license, which names phase 3 — and **not** a spelling trick.
- **All 10 term-3 tags live in exactly the seven files 3-i edits**, and in no others (§9/M2; round 2 reproduced this: `git grep -c "CTRL read 3 "` over the four walked roots returns 10 tags in 7 files, `crates/phase-ai/src` = 0, and the 7 are a subset of 3-i's 9). Term 3 is this sub-phase, entire — the strongest coherence evidence for this cut. **Two of those 10 carry an arrow-target type spelling this sub-phase falsifies, and V-CENSUS-i now covers it (§17/R3-E).**

### 6. T1 / T2 under §1's counting rule

**T2 = 9** scope paths (the nine production paths in §5.2). Excluded outright:
`crates/engine/tests/integration/` (test directory). `client/src/adapter/types.ts` is counted as
**its own path** — and per §1 that is not merely the conservative direction but the only reading
the grouping clause supports, since the clause's subject is a committed generated artifact or a
same-basename locale mirror and `types.ts` is neither (R2-D). **No protocol-version surface is
in this list, so §1.1's exclusion moves nothing here either.**

**This is a change from revision 2's 10, and the derivation is: 10 − `StackEntry.tsx`, moved
to 3-ii by R2.** Both 9 and 10 are defensible and the figure moves **away** from the threshold,
so it cannot hide a firing. §8 carries the sensitivity table. **No round-2 finding, no round-3
finding and no new finding in revision 5 adds a path:** R2-A's two census occupancies and the
two production rustdoc occupancies are inside files 3-i already lists; R2-B's `engine.rs` is
unforced; R2-G's protocol surfaces are phase 4's; D-SERDE-SHAPE leaves `types.ts` in scope under
both branches; **R3-A/D-FENCE-ADMIT lands in `game_state.rs` (#1) and `derived_views.rs` (#2);
R3-E's six prose occupancies are in `game_state.rs`, `stack.rs`, `planner/mod.rs` and the
census, all already listed or test-excluded; R3-B, R3-C, R3-D and all four minors are
expressional.**

#### Closure argument for the 9 — FOUR layers, each with a command (R2-B, R2-G, and the defect class)

**Revision 3's closure was `{the 7 bridge callers} ∪ {their declared types} ∪ {those types'
production consumers} ∪ {the translation mirrors of those types}`, and three of its terms were
asserted in prose rather than enumerated by a command. That is the defect class round 2 named,
and the repair is to apply §4.1's own device uniformly.** Each term carries the command that
regenerates it.

1. **The forced call sites.** Measured and enumerated in §2.2.
   Command: `git grep -c "controller_for_unwidened_representation" -- crates client ':(exclude)crates/engine/tests'` → **7 rows / 12 occurrences** at this base (the 7 caller files, `game_state.rs` contributing 6), nothing after 3-i. **The whole-repo total is CMD-16's 16 = these 12 + the census's 4** — stated as the reconciliation because the mismatch between an assembled 17 and this command's 12 is precisely what R3-B caught.
2. **Their declared types.** The three in §5.1, by declaration symbol — **each now with its own absence-shape decision: D-SERDE-SHAPE (display), D-FENCE-ADMIT (fence), and the derived `{0:?}` render (`UnknownController`, minor 1).** Revision 4 decided one of three; the asymmetry was R3-A.
3. **Those types' production consumers — stated as a command over the WIDENED MEMBER, not as a
   prose claim about where callers live (R2-B).** Revision 3 said *"the fence's consumers are
   all in test files."* **That is false:** `crates/engine/src/game/engine.rs:11883`
   is `.map(StackResolutionEntryFence::capture)` in **production**, because the `#[cfg(test)]`
   at `:11136` is a three-line `#[path = "engine_auto_pass_decision_tests.rs"] mod auto_pass_decision_tests;`
   **declaration**, not a block — so nothing after it is inside a test module — and `:11883`
   sits in a production fn assigning `state.stack_resolution_session`. **The sweep over
   `capture` returns 24 sites, not the five round 2 enumerated** — which makes the finding's
   point twice over: **an enumerated closure beats a prose claim, and even an enumeration can
   be partial, which is why the term is a command and not a list.**
   **It is also the wrong question**, and that is the durable repair: `capture`'s signature does
   not change, so **no** `capture` caller is forced, in production or in test. The
   decision-bearing question is who reads the **widened member**:
   ```sh
   git grep -nE "(fence|captured|fences|entry_fence|resolution_entry)\.controller\b" -- crates client
   ```
   → **exactly one line**, `game_state.rs:47676` (`assert_eq!(fence.controller, PlayerId(0));`),
   an inline test in a file already path #1 of 3-i's nine, which the widening turns into a
   forced repair to `Some(PlayerId(0))` — the same mechanism as V-RC's pattern binding, and
   **V-FENCE-ADMIT's positive control.** `StackEntryDisplay.controller` has **one** Rust
   production consumer (its own projection, in `derived_views.rs`); `UnknownController`'s is
   `cr733_resolved_stack_push.rs` (test). **T2 stays 9 and no verdict moves.**
4. **The mirror layer.** Closed by §4.1's member-keyed reverse sweep — 10 declarations, two
   mirrors, the fence and the error variant provably absent from `client/` and `engine-wasm`
   entirely, verified twice independently.
5. **A FOURTH TERM — hand-maintained protocol-surface declarations (R2-G).** These are
   committed, consume one of 3-i's three widened types, and **no instrument in this repository
   reds on a Rust type's shape change** — `scripts/check-protocol-version.mjs` →
   `checkProtocolHistory` (`scripts/protocol-versions.mjs:84`) is an **append-only integrity
   check** over the ledger's own historical blobs (read: it resolves a base ref, `ls-tree`s
   `protocol/`, and compares prior blobs byte-for-byte), and it reads nothing from Rust source.
   §2.1's root cause holds a fortiori. Command:
   ```sh
   grep -l "<TypeName>" protocol/baseline.json protocol/changes/*.json
   git grep -n "<TypeName>" -- client/src/network/protocol.ts crates/lobby-broker/src/protocol.rs
   ```
   **Correctly NOT a 3-i scope miss** — §5.4 defers every protocol surface to phase 4, and
   `#[serde(transparent)] PlayerId` plus D-SERDE-SHAPE's absent-key branch
   mean no wire byte moves in 3-i. Two corrections to round 2's version of this finding, both
   measured and both widening the gap, are at §16/R2-G.

**The set is closed at 9 and the margin to T2's threshold is 4 paths.**

**T1 = 1 under the charter's unit definition, 2 under the strictest alternative reading.** One:
this is a single mechanic — *a representation destination declares absence* — and the nine paths
are that mechanic's destinations and mirrors, which cannot change shape independently because
each one's type **is** the accessor's return type. That is the charter's own lockstep argument
for phase 1 (*"the read rewrites are that mechanic's call sites; the vocabulary is that
mechanic's API surface, not a second mechanic"*). Two, if the display mirror is read as a second
mechanic. **The 2-reading is weaker in revisions 3–5 than in revision 2**, because the component
moved out and what remains in the client is one mirror declaration. **D-FENCE-ADMIT adds no
unit: it is the same mechanic's third destination declaring absence, and it is the decision the
other two already carry.**

**Conjunction: FAILS under both readings — T2 = 9 < 13.** T2 is the binding constraint, so no
unit-count argument can re-fire it. **No recursion.**
---

## §6. PHASE 3-ii — "Make absence representable"

### 1. Goal

Widen `StackEntry.controller` to `Option<PlayerId>` and land `StackEntry::combat_damage` as the
only producer of `None`, making *"no controller **iff** the kind is combat damage"* a type-level
fact at every construction site. **Carry the wire mirror across with it (R1) and repair its two
TS consumers (R2).** Retire the instrument reader **and correct the four prose claims whose
referent the retirement removes (V-PROSE-ii)**, decide the CR 608.2h delegation question the
widening arms, and land the four claims that are the type change's own measurements (1, 2, 6, 7).
**This is the first phase in which a controllerless object exists — and therefore the first in
which any absence is observable in any language, and the first on which D-FENCE-ADMIT's widened
admission has a board that can exercise it (§5.1).**

### 2. Scope-path hints (literal paths, no globs)

Production:
- `crates/engine/src/types/game_state.rs` — the field's type and serde shape; `StackEntry::combat_damage`; `by_default_controller`'s body; `replace_controller`'s body; the instrument reader's deletion, **which carries away the two rustdoc cross-references 3-i corrected or superseded (V-DEST)**; and the roster's second name-drop at census `:84` (§16/R2-A)
- `crates/engine/src/types/game_state_size.rs` — claim 6 (counted unconditionally, by the charter's own name)
- `crates/engine/src/game/ability_utils.rs` — `last_known_permanent_controller`, the CR 608.2h decision (§(h))
- `crates/phase-ai/src/planner/mod.rs` — the direct controller fold, the whole-entry JSON fold, the replica's re-derivation, **and the two prose claims at `:3050` and `:3112` whose referent the instrument reader's retirement removes (V-PROSE-ii, §17/R3-E)**
- `crates/phase-ai/src/tactical_gate.rs` — the instrument reader's two callers (inline `#[cfg(test)]`-only; **counts** under §1's reading X)
- `client/src/adapter/types.ts` — the **wire** mirror (`:2248` `controller: PlayerId` → nullable), per R1. The file is also edited by 3-i for the display mirror; the two edits are disjoint by declaration (`:2248` vs `:2312`), and under the counting rule the path counts once in each sub-phase that edits it
- `client/src/components/animation/cardVfx/cardFlightSpecs.ts` — `casterId: entry.controller` at `:101`. The **one** `tsc` error the wire mirror forces, readable from three declarations with no build: `:83` declares `casterId: PlayerId`, `:101` assigns `entry.controller`, and **`client/src/animation/damageCause.ts:29`** types `entry` as `StackEntry | undefined`. **Round 2 independently derived this from the same three declarations and confirmed it is the only one.** Note the two files are in **different trees** — `damageCause.ts` is **not** under `cardVfx/` (minor 4)
- `client/src/components/stack/StackEntry.tsx` — the badge guard at `:212` and the seat-initial interpolation at `:215-218`. **Moved here from 3-i (R2).** This is where `liveController` first becomes nullable and where the §2.1 fail-open goes live

Test (excluded from T2):
- `crates/engine/tests/integration/stack_entry_controller_classification_census.rs` — **including the two prose claims at `:858` and `:914` whose referent the retirement removes (V-PROSE-ii)**, `.../combat_damage_stack_object.rs`, `.../cr733_resolved_stack_push.rs`, `client/src/components/stack/__tests__/`

### 3. Verification plan

| row | what it proves | status |
|---|---|---|
| **V-C1** (`StackEntry` half) | wire identity: `Some(PlayerId(n))` → literal `n`; `PlayerId(0)` → `json!(0)` and **not** absent | lands here |
| **V-C2 / V-C2-TEST** | the key became optional, **and the type change did it, not an attribute**; remove the `"controller"` key and assert `by_default_controller() == None`, with the key-present positive **first**. Modelled on `extra_phase_identity_defaults_when_absent`. Carries the dependency-bump motivation | lands here |
| **V-C6** | claim 6: the compile-time ceiling still holds without being widened; the before/after `size_of::<StackEntry>()` **pair** is reported either way and the table row is edited **iff** the pair differs, never to match an expectation. The row's `344` is an **aarch64, explicitly not-re-measured** figure (the module's own note); an x86_64 pair is not comparable to it, the delta is **unattributed by anyone**, and a touched row records its target triple | lands here |
| **V-C7** | no production path constructs a controllerless entry: enumerate `StackEntry::combat_damage(`'s callers by compiler-visible reference and classify each test or production | lands here |
| **V-RT1 / V-RT2** | a controllerless entry round-trips; an entry built by `new` round-trips unchanged; `PlayerId(0)` specifically → `Some(PlayerId(0))`, never `None` | lands here |
| **V-RT3** | the fence round-trips in **both** shapes; the existing legacy-keyed-pin normalization test stays green including its both-encodings-refused leg. **Reach guard carried from §5.6:** the repaired `game_state.rs:47676` assertion (`Some(PlayerId(0))`) is the fence's only controller read and is the positive control here. **Extended this revision:** the row also exercises **D-FENCE-ADMIT's chosen branch on a board where a capture CAN be `None`** — the first such board — and asserts that a forged payload omitting `controller` does **not** compare equal to a legitimately captured controllerless fence under whichever branch 3-i chose (§5.1) | lands here (the fence widened in 3-i; its controllerless shape first exists here) |
| **V-R2** | **inherited from 3-i.** No seat attributed to a controllerless entry in `DerivedViews`, with the controlled entries on the same board reporting their own seats as the reach guard, the **stolen**-object and **ability**-entry siblings, and the revert-to-non-optional sharpness that reds on **seat 0** | lands here |
| **V-R2F** | **moved here from 3-i (B-B).** Badge **absent** and seat colour neutral for an absent controller, with a paired positive in the same file rendering the badge. **Testable here and not there:** with the wire mirror widened, `Partial<StackEntry>` yields `controller?: PlayerId \| null`, so the fixture can express absence; and **both** `??` limbs are nullable, so `:210` no longer totals the absence away. The guard must be a **distinct null check, never the `??`** — `:210`'s own comment records that the `??` is *"this file's own established structural fallback for a prop the sole production caller always supplies … not a semantic choice between two engine fields"*, so reusing it for semantic absence would be the totaling the Rust census forbids by name, in the one language where no build can catch it. The two existing fallback-chain tests (`StackEntry.test.tsx:547`, `:590`) stay green, and `:590`'s name (*"never to seat 0"*) is re-read against the new type rather than assumed | lands here |
| **V-MIRROR-ii** | the wire mirror matches its authored source; `cardFlightSpecs.ts` compiles; and §4.1's **member-keyed reverse sweep** returns no unnamed mirror for `StackEntry`. Paired positive: the sweep returns `StackEntry -> controller: PlayerId` at this base | lands here |
| **V-PROSE-ii** | **new, this revision (§17/R3-E).** The four prose claims whose **referent** the instrument reader's retirement removes are corrected or relocated, by §9/M9's device (correct the dangling half; relocate the measurement, do not delete it), and **none is consumed in silence**: `census:858` and `census:914` (both narrating phase 1's routing of three sites *through* `controller_for_unwidened_instrument()`), `planner/mod.rs:3050` (*"THE ONE DIVERGENCE … through `StackEntry::controller_for_unwidened_instrument()`"* — the stated **instrument** of the replica test) and `planner/mod.rs:3112` (*"this line now reads `entry.controller_for_unwidened_instrument()`"*, inside the repair protocol that **itself** names *"the next certain arrival is PHASE 3's WIDENING"*). **`:3050` is the load-bearing one**: it declares the deliberate divergence that makes the replica test an instrument at all, so retiring the reader without re-stating the divergence silently removes the test's own account of what it measures. Regenerating command is §15's settled sweep, run for `controller_for_unwidened_instrument` | lands here |
| **V-ABSENT-SPELL** (behavioural half) | **inherited from 3-i.** Each of the four rendered-absence spellings is now driven by a real controllerless entry and asserted. **The two universal constraints are discharged by D-ABSENT-PROPERTY's property (R2-E, restated per minor 2), with the live absent render as the reach guard** — not by a single present/absent fixture pair | lands here |
| **V-RC** (absent leg) | the replay diagnostic carries `UnknownController(None)`, with the repaired `Some(PlayerId(99))` pattern binding as positive control, **and the rendered text asserted on both arms** (minor 1) | lands here |
| **V-TR1 / V-TR2 / V-TR3** | the two transposition rows and phase 1's differential. `quick_state_hash` and `search_position_hash` are `pub` (`planner/mod.rs:385`, `:557`); `replica_quick_state_hash` is a nested fn inside the inline test (`:3154`), so **V-TR3 must be inline in a walked root**. Subject measured: `planner/mod.rs:460`'s `if let Some(c) = …{ c.hash(..) }` already carries `DEFERRED(phase 3)` for term 4's distinguishing obligation. **Sequenced against V-PROSE-ii**: the replica test's divergence prose is `:3050`, inside the same doc block this row's subject lives in | lands here |
| **V-608** | the CR 608.2h decision at `last_known_permanent_controller` is made, annotated and tested in whichever direction is chosen | lands here |
| **V-DM** | the declaring file's field-access derivation rule holds after the change: the same command, the same enclosing functions minus the two deleted | lands here |
| **V-PUSH** | the census's push arm has a subject and its plants discriminate | lands here (mechanism); 3-iii adds rows |
| **V-CENSUS-ii** | green after 3-ii's own in-scope census edits, with the term-3 token retention **and arrow-target type spelling** asserted as in V-CENSUS-i, **and the `:84` roster's second name-drop asserted here** | lands here |
| **V-WA**, **V-1a**, **V-1b-A/B**, **V-2-BN/RH**, **V-RIDER-Q/N**, **V-R1**, **V-R1F**, **V-5K**, **V-5P-a/b/c**, **V-6-DISP/SET**, **V-E**, **V-CENSUS-iii** | — | **`DEFERRED(phase 3-iii)`** |
| D-FENCE-ADMIT's **enforcing** gate | the restore chokepoint refuses rather than serde | **`DEFERRED(phase 4)`** — §5.1, §5.4; round 13's phase-4 restore row is written for this shape |

**A hard constraint on this sub-phase's test placement, derived from F5 and measured:**
`PUSH_AUTHORITY_NEEDLES` is exactly `&["StackEntry::combat_damage("]` (census `:763`),
`CONTROLLERLESS_PUSH_AUTHORITIES` is `&[]` (`:759`), and the census's header declares inline
`#[cfg(test)]` modules inside walked `src/` files **in**. So any occupancy of the constructor's
spelling in `engine/src`, `phase-ai/src`, `manabrew-compat/src` or `phase-llm/src` reds
`no_undeclared_controllerless_push_authority`. **V-TR1/2/3 need an inline occupancy in
`planner/mod.rs`.** Therefore the census's **test-scoped roster lands here, not in 3-iii** — with
F5's required modification (§9/F5). Everything else this sub-phase needs from the constructor is
placed in `crates/engine/tests/integration/`, which the reader key does not walk.

### 4. Deferral list

- Every behavioural leg of the narrowing vocabulary, the two elimination rows, V-WA, and the term-5/term-6 re-checks → **phase 3-iii**
- `CONTROLLERLESS_FIXTURE_AUTHORITIES`' additional rows → **phase 3-iii**
- the §(e) *gate* for mechanism (i) and (ii) shapes, if built → **phase 3-iii**
- **D-FENCE-ADMIT's enforcing restore-admission gate** → **phase 4**
- the refusal half of the iff — a combat-damage entry that *has* a controller — the write authority's exhaustive kind match, the replay/restore admission gates, `PROTOCOL_VERSION` / Bump #1, parent-charter row 3 → **phase 4**
- the three surviving controllered combat-damage fixtures → **phase 4**
- 3c and 3d items as in §5.4

### 5. Seam notes

- `game_state.rs` shared with 3-i and 3-iii (see §5.5).
- **The surface held green across the 3-i → 3-ii seam, restated because revision 2's statement
  was false (B-A).** Revision 2 said *"nothing downstream of the accessor changes shape here."*
  **That is wrong**, and B-A is the proof: the **wire** mirror and its two consumers change
  shape here, because `StackEntry.controller` is the authored source the wire mirror translates.
  The true statement: **the three Rust destination types widened in 3-i do not change shape
  again here** — which is why this sub-phase's forced Rust blast radius is three files plus the
  size file rather than seventeen — **and the client-side cost of the field's widening is
  exactly three paths, enumerated and closed at §4.1.**
- **What this sub-phase inherits from 3-i that is NOT a shape change, and must not be mistaken
  for one:** D-FENCE-ADMIT's decode admission (§5.1). The fence's *serialized* shape is settled
  in 3-i; what 3-ii supplies is the **first board on which a captured fence can hold `None`**,
  which is what makes the admission exercisable. V-RT3 carries it. **Recording this as a seam
  note rather than a scope change is deliberate: no path moves.**
- `crates/engine/src/game/ability_utils.rs` enters by §(h) and is **not** compiler-forced — §(h) measures that both `last_known_permanent_controller` and `stack_object_controller` are already `Option<PlayerId>` on both sides, so the widening changes the inner body and **not** the signature, and *"Phase 3 will get no type error here."* A standing-class addition the orchestrator admits at scope-freeze; it re-counts T2 (done below).
- **CR 608.2h, re-verified by me in this worktree's copy (md5 `89cb0227…`) and with revision 3's one-word drift corrected (§13):** *"If an effect requires information from the game (such as the number of creatures on the battlefield), the answer is determined only once, when the effect is applied. If **the** effect requires information from a specific object, including the source of the ability itself, the effect uses the current information of that object if it's in the public zone it was expected to be in…"* The decision is this sub-phase's plan to make and annotate; the charter attributes it and does not pre-empt it.
- **§(h)'s backstop-blind population is this sub-phase's to enumerate**, and the **derivation rule — not a figure** — is: among the functions in `crates/engine/src` and `crates/phase-ai/src` returning `Option<PlayerId>`, those whose body `return`s another `Option<PlayerId>` **controller authority** directly. Command: `git grep -nE "fn [a-z_0-9]+\([^)]*\)[^;{]*-> *Option<PlayerId>"` (its result is the *outer bound*, not the population). Known authorities to chase: `stack_object_controller`, `by_default_controller`, `announcement_window_controller`, `targeting_source_controller`, `last_known_permanent_controller`, `source_controller_or_lki`. One member is measured (`last_known_permanent_controller`, `ability_utils.rs:908`); the rest are this sub-phase's first act.
- **One narrowing authority this sub-phase must not break, measured in §2.3:** `controlled_by_other_seat` (`game_state.rs:22167`) is the centralized absence⇒false helper behind 15 occupancies, with its absent verdict pinned by `controlled_by_other_seat_answers_false_for_an_absent_controller` (`:59686`) **and two paired positive reach-guards**. Nothing in 3-ii changes its signature; its test is the reason the exclusion population is 0, and 3-ii's completion gate should confirm it still passes rather than assume it.

### 6. T1 / T2 under §1's counting rule

**T2 = 8** scope paths: `crates/engine/src/types/game_state.rs`,
`crates/engine/src/types/game_state_size.rs`, `crates/engine/src/game/ability_utils.rs`,
`crates/phase-ai/src/planner/mod.rs`, `crates/phase-ai/src/tactical_gate.rs`,
`client/src/adapter/types.ts`,
`client/src/components/animation/cardVfx/cardFlightSpecs.ts`,
`client/src/components/stack/StackEntry.tsx`. The census, the three integration-test files and
`client/src/components/stack/__tests__/` are excluded outright (test directories).
`tactical_gate.rs` is inline-`#[cfg(test)]`-only and **counts**, under reading X applied to
every file. **No protocol-version surface is in this list** (§1.1).

**This is a change from revision 2's 5, and the derivation is: 5 + 3 client paths, by R1/R2
(§10/B-A).** The round-1 review's arithmetic for this attribution was 7; mine is 8 because I
attribute `StackEntry.tsx` here as well, by R2. **Rounds 2 and 3 both re-derived 8 and
reproduced it.** **V-PROSE-ii adds no path** — all four of its claims are in `planner/mod.rs`
(already listed) and the census (test-excluded).

**T1 = 4 under the strictest reading** — the type widening + constructor; the AI key-fold and
instrument retirement; the CR 608.2h delegation decision; **and the client-side absence
representation** (mirror + two consumers), which revision 2 did not have to count. Fires. I
decline to argue it down, because the verdict does not need it.

**Conjunction: FAILS — T2 = 8 < 13, with a margin of 5 paths.** T2 is binding.

---

## §7. PHASE 3-iii — "Prove the narrowing vocabulary"

### 1. Goal

Land the behavioural leg for **every term** in phase 1's narrowing vocabulary, which only became
constructible when phase 3-ii landed, plus the two parent-charter elimination rows and the
write-authority observation row. Prove the vocabulary; **do not revise it** — a term that proves
wrong here is a decision revision against phase 1, not an edit (round 13's out-of-bounds clause,
carried verbatim into this sub-phase; see §12).

### 2. Scope-path hints (literal paths, no globs)

Production (each edited only inside its inline `#[cfg(test)]` module):
- `crates/engine/src/game/engine.rs` — V-1a's harness, V-1b-A, V-1b-B, V-RIDER-N (`priority_auto_pass_decision` at `:10374` and `entry_announces` at `:4907` are **private**; the controller read is at `:4926`, via `controlled_by_other_seat`). **Note for this sub-phase's planner, from §5.6/R2-B: this file's `#[cfg(test)]` at `:11136` is a three-line `#[path]` module DECLARATION, not a block, so a new inline test region must be placed deliberately and `:11883` onward is production.**
- `crates/engine/src/game/filter.rs` — V-2-BN (`matches_stack_target_filter` is `pub(crate)` at `:4829`)
- `crates/engine/src/ai_support/evoke.rs` — V-2-RH (`candidate_is_opponent_stack_object` is private at `:342`; the file holds **zero** `#[cfg(test)]` today, so this phase adds a new test region; its site is the split-chain shape at `:361`)
- `crates/engine/src/game/precast_copy_shortcut.rs` — V-RIDER-Q (`stack_contains_only_chain_and_magecraft` is private at `:762`; **zero** `#[cfg(test)]` today)
- `crates/engine/src/types/game_state.rs` — V-WA's inline leg on `replace_controller`. **This leg adds a WRITE-KEY MEMBER and must carry the admissible classification; see §7.5 (§17/R3-F).**

Candidates this sub-phase's own plan must resolve and re-count (named so they are not discovered
at implementation): `crates/engine/src/ai_support/prospective_mana.rs` (V-RIDER-Q's
existential-sibling hostile fixture) and `crates/engine/src/game/casting.rs` (V-2-RH's
second-authority hostile, `targets_commit_crime`, `pub(crate)`). Each, if a leg lands there, adds
one path — **and the conjunction's verdict is insensitive to both** (§7.6).

Test (excluded from T2): `crates/engine/tests/integration/stack_entry_controller_classification_census.rs`,
and a new module under `crates/engine/tests/integration/` for the two elimination rows, with its
`mod` line in `crates/engine/tests/integration/main.rs` — **never a new top-level test file**, per
`no_top_level_test_binaries`.

### 3. Verification plan

| row | what it proves |
|---|---|
| **V-R1** | parent-charter row 1: a controllerless stack object survives a player leaving. Harness: `elimination::eliminate_player` (`pub`) **called directly, not a cast-pipeline test**. Three same-board controls in one fixture: the leaver's own triggered ability **is** removed, a third seat's object is **not**, an object the leaver cast but a survivor now controls is **not**. Sharpness: mutate the sweep's affirmative comparison to its negative form so absence matches the leaver. **Acceptance of a phase-1 seam** |
| **V-R1F** | row 1's resolution-frame leg, both legs pinned together, with the second leg's board carrying the same controllerless object as its reach guard. Sharpness: **not** the chartered mutation (§9/F3) but the substitute at `elimination`'s active-frame predicate, **and the leg owns its own sharpness** via a fixture with `cast_controller ≠ controller` (§9/M4) |
| **V-1a** | "mine" is false for a controllerless entry, pinned in the same assertion as "mine" being true for an entry I do control |
| **V-1b-A** | term 1b's CR 117.3d auto-pass leg, **in its measured-correct polarity** (§9/F2), with the two fixture exclusions pinned (§9/M5) |
| **V-1b-B** | term 1b's announcement-proposer leg: a controllerless entry is **not** dropped; an opponent-controlled one **is** |
| **V-2-BN** | "an opponent's" is false for a controllerless entry, pinned in the same assertion as "mine" being false; an **unconstrained** filter still matches it |
| **V-2-RH** | the opponent-scoped stack-object query does not match a controllerless entry, paired on the same board with a genuinely opponent-controlled entry that **is** matched |
| **V-RIDER-Q** | the universally quantified affirmative goes false the moment a controllerless entry is on the stack (fail-closed), with an all-controlled board as the positive control and the existential sibling as the asymmetry hostile |
| **V-RIDER-N** | the negated predicate's enclosing expression answers as its recorded derivation says; shares V-1b-B's test |
| **V-5K** | for each exclusion-shaped 5-K site, the guarding construct is **stated** and the guard precedes the read; the unreachability-for-a-spell is **argued from the CR 112.2 warrant, not tested**, and the plan says which it is |
| **V-5P-a/b/c** | the 5-P roster is still green, still sharp under M1–M3, still cardinality 1; **no leg this phase adds drives a controllerless object into a 5-P site**, argued and enumerated; the roster is handed to 3c with its obligation intact |
| **V-6-DISP / V-6-SET** | every term-6 site's recorded **disposition** is still in force, per site and **by disposition, not by count**; the `delegated` site's **both conjuncts of limb (i)** and limb (ii); the set has not silently grown. **This leg asserts no count, here or anywhere** |
| **V-WA** | the write authority driven against a controllerless-kind entry, recording what it does today; the refusal `DEFERRED(phase 4)`. **Census obligation attached — see §7.5** |
| **V-PUSH** | the roster's additional rows and their plants |
| **V-E** | the §(e) standing gate, if this sub-phase elects to build it (see Deferral list) |
| **V-CENSUS-iii** | green after 3-iii's own in-scope census edits, with term-3 token retention asserted as in V-CENSUS-i, **and the write-key arm green on V-WA's new member (§7.5)** |

All of these are **behavioural and land here; none is deferred further.** Interim structural
verification does not apply — this sub-phase's whole content is discriminating tests.

### 4. Deferral list

- the refusal half of the iff; the write authority's exhaustive kind match; the replay and restore admission gates **including D-FENCE-ADMIT's**; `PROTOCOL_VERSION` / Bump #1; parent-charter row 3; the three surviving controllered combat-damage fixtures → **phase 4**
- the first production push, the 5-P roster's re-adjudication, a new manabrew unsupported-capability code → **3c**
- `cargo ai-gate` on claims 1 and 7 together, for this run's contribution only → **3d**
- `StackObjectClass` and the remaining 3b/3c/3d list → **not in this run**
- **The §(e) standing gate.** §(e): *"If phase 3 wants this class gated rather than audited by hand, the gate has to be built; it does not exist today. Treat that as named phase-3 work, not a drive-by."* This revision **attributes** it here and does not mandate it: §2.4 measures the reachable population at one already-closed site, so a standing gate here would be armed-but-vacuous in the same way `CONTROLLERLESS_PUSH_AUTHORITIES` is today. **This sub-phase's plan decides build-or-defer-to-3c and states which**, with the argument; silence is a defect. My own view, labelled as a view: 3c is where the population stops being inert, so 3c is where the gate earns its keep — **but §2.3's taxonomy, its `controlled_by_other_seat` finding, AND the classifier in §2.3 (which runs, and which round 3 reproduced cell-for-cell) should be written into the census's prose here regardless**, because that is the artifact a 3c planner will look for.
- the five pre-existing out-of-span `CR 603.7a-c` / `a-b` citations (§(c)) → **not in this run**; nobody owns them, and E1 records them as a standalone cleanup, explicitly not charter work.
- `expression_end`'s literal-blindness (§(c)) → **not in this run** unless this sub-phase's plan elects it as named work; declined as out-of-round three times already. **Note its one live consequence, carried from §5.5: it is why 3-i's `match … None => String::new()` existence proof is sound on the `FORBIDDEN`-token class and unproven on the truncation class.**

### 5. Seam notes

- Four of the five paths are edited **only** inside inline `#[cfg(test)]` modules; two of those files (`evoke.rs`, `precast_copy_shortcut.rs`) have **zero** `#[cfg(test)]` today and gain a new region (round 3 re-measured both as zero, asked as an absence rather than read off a histogram). This is exactly the content Entry 236 §C.3 identifies as T2's subject, isolated into one sub-phase — the split's purpose.
- **THE WRITE-KEY OBLIGATION ON V-WA's NEW SITE, which no prior revision stated (§17/R3-F).**
  §7.2 gives 3-iii *"`crates/engine/src/types/game_state.rs` — V-WA's inline leg on
  `replace_controller`"*, and that leg **creates a new write-key member**, because
  `WRITER_NEEDLE` is `".replace_controller("` (census `:1020`, read verbatim) and the four
  walked roots include `crates/engine/src`, inline `#[cfg(test)]` modules **in**. Measured:
  `every_writer_key_member_goes_through_the_authority` (census `:3795`) walks every write-key
  member and takes its verdict from `writer_member_defect` (`:3778`, read verbatim), which
  returns `WriterKeyDefect::NoClassification` for a member with **no** tag and
  `NotTheAdmissibleClassification` for a tag lacking `WRITER_KEY_ADMISSIBLE_TAG` — which is
  exactly `"CTRL write kind-warranted-write"` (`:3750`, read). The population assertion is a
  **floor** and not an exact occupancy (`:3831-3840`), so **growing is fine** — and the arm's
  own comment says why, in capitals: *"the loop above already visits EVERY member and reds any
  new one that is untagged or mistagged, so the GROWING direction is covered by the verdict
  itself. An `== 8` would therefore add no detection while reding on a correctly tagged NEW
  write site."*
  > **So: V-WA's new inline site must carry the single admissible `CTRL write
  > kind-warranted-write` classification. Untagged, it reds `NoClassification`; mistagged, it
  > reds `NotTheAdmissibleClassification`.** §7.5 already carried the analogous note for the
  > *push* spelling (F5 guard 2) and for `engine.rs:11136`; the write-key obligation is the same
  > shape and was absent. **V-CENSUS-iii asserts it.** **I read the arm, its predicate, its
  > admissible-tag constant and its floor comment; I did not run it** — and the floor comment's
  > own statement of the growing direction is what makes this a reading rather than an
  > inference (§14.2).
- **The census's F5 guard-2 fail-open is live and must be named here, not silently relied on:** a `#[cfg(test)]` that is not at file end, or a non-test item after one, satisfies a line-position guard for a production line. Measured instance: `crates/phase-ai/src/tactical_gate.rs` carries a **second** `#[cfg(test)]` at `:809` in addition to the file-end one at `:2263` (rounds 1, 2 and 3 all re-measured both positions, and round 2 confirmed **no top-level item after `:2263`**; round 3 adds that a third apparent match is inside a comment). The guard keeps the arm fail-**closed** for the production push spelling 3c owns — a production push in a file with no `#[cfg(test)]`, or above it, still reds — and that, not completeness, is its stated purpose. **`engine.rs:11136`'s `#[path]` declaration (§5.6/R2-B) is a second instance of the same shape and is on the record.**
- `game_state.rs` shared with 3-i and 3-ii (V-WA's inline leg only).

### 6. T1 / T2 under §1's counting rule

**T2 = 5** scope paths as listed, **6 or 7** if both named hostile-fixture candidates
materialize. The census and the new integration module are excluded outright (test directory).
**Unchanged from revisions 2, 3 and 4; rounds 2 and 3 both reproduced it.** **No
protocol-version surface is in this list** (§1.1), and **R3-F adds no path** — it is an
obligation on a site `game_state.rs` already carries.

**T1 = 1 under the charter's unit definition, up to 7 under the strictest possible reading** (one
per term). One: this sub-phase implements no mechanic — it **proves** one. The vocabulary *is*
phase 1's accessor mechanic's API surface (round 13: *"the **vocabulary is that mechanic's API
surface**, not a second mechanic — it is the set of narrowings the accessor's return type admits,
and it cannot exist apart from the accessor; the census and the cache-key assertion are that
mechanic's discriminating tests"*), and discriminating tests are not units. I state the
7-reading because it is the one most hostile to this split.

**Conjunction: FAILS even at T1 = 7 — T2 = 5–7 < 13, with a margin of at least 6 paths.**
T2 is binding.

---

## §8. RECURSIVE PHASE-FIT CHECK — THE FIGURES, RE-DERIVED AND THRICE REPRODUCED

| phase | T1 (units) | T2 (scope paths) | T1 fires? | T2 fires? | conjunction |
|---|---|---|---|---|---|
| **3** (as chartered, for reference) | **5** | **17** | yes | yes | **FIRES** |
| **3-i** | 1 (2 strictest) | **9** | 1: no / 2: yes | **no** (margin 4) | **fails** |
| **3-ii** | **4** (strictest) | **8** | yes | **no** (margin 5) | **fails** |
| **3-iii** | 1 (7 strictest) | **5** (7 worst case) | 1: no / 7: yes | **no** (margin 6) | **fails** |
| **4** | 4 | **8** under round 13, which governs (**3** under the worktree's skill copy — §1.1) | yes | **no** (margin 5, or 10) | **fails** |

**All three charter reviewers re-derived these figures independently and reproduced them**
(round 1: 10 / 5 / 5–7 against revision 2; round 2: 9 / 8 / 5–7 against revision 3, margins
4 / 5 / 6; round 3 against revision 4: *"§5.2 = 9 production paths, §6.2 = 8, §7.2 = 5 (6–7
with both named candidates). All ten listed files exist. None of my findings adds a path… No
re-firing, under any T1 reading."*).

**Groups used:** no sub-phase touches a committed generated artifact or an i18n mirror, so no
grouping reduces any count — and per §1/R2-D that is stated as the grouping clause having
**no subject in this run** rather than as a conservative choice. `client/src/adapter/types.ts`
holds **two** mirrors and is edited by **two** sub-phases; under the counting rule it counts
**once in each sub-phase that edits it** (per-phase scopes may overlap on shared paths), so it is
not a double-count. Directory entries were expanded to concrete files before counting;
`crates/engine/tests/integration/` and `client/src/components/stack/__tests__/` expand to test
files and are excluded outright. Inline `#[cfg(test)]` modules add no path and excuse no
enclosing file (reading X), which is why `tactical_gate.rs` counts in 3-ii and all four
vocabulary files count in 3-iii. **Protocol-version surfaces: none in any phase-3 scope, so
§1.1's exclusion changes no phase-3 figure; it changes phase 4's 8 to 3 and is recorded there
with its precedence (§1.1, §11 item 7).**

**Sensitivity, so no arrangement is left unchecked. T2 stays < 13 in every one:**

| arrangement | 3-i T2 | 3-ii T2 | conjunction |
|---|---|---|---|
| **revisions 3, 4 and 5 (R1/R2): wire mirror + both consumers → 3-ii** | **9** (margin 4) | **8** (margin 5) | **fails in both** |
| revision 2's figures, uncorrected | 10 (3) | 5 (8) | fails in both |
| round 1's alternative: all client paths → 3-i | 11 (2) | 5 (8) | fails in both |
| `StackEntry.tsx` kept in 3-i, rest → 3-ii | 10 (3) | 7 (6) | fails in both |
| **round 2's hypothetical: `engine.rs` forced into 3-i (R2-B)** | **10** (3) | 8 (5) | **fails in both** |
| **D-SERDE-SHAPE's branch where `types.ts` needed no edit** | **8** (5) | 8 (5) | **fails in both** |
| **D-FENCE-ADMIT's (γ) branch, which touches the fence's existing `Deserialize` in a file already in scope** | **9** (4) | 8 (5) | **fails in both** |

**Why the check is robust and not a near miss.** In all three sub-phases **T2 is the binding
constraint**, failing with margins of 4, 5 and 6 paths. The conjunction therefore cannot be
re-fired by any re-argument of unit counts — the single most contestable input, and the one the
draft plan and the orchestrator between them re-litigated three times. I deliberately report
each sub-phase's T1 at its **highest defensible** value for this reason. The only route to a
second-level firing is a sub-phase acquiring 4 (3-i), 5 (3-ii) or 6 (3-iii) further scope paths;
each sub-phase's §x.5/x.6 states its closure argument; and per `:3032-3034` any standing-class
extension the orchestrator admits at scope-freeze re-counts T2 over the extended list and
re-evaluates the full conjunction. **T2 alone never triggers a split.**

**NO FINDING IN ANY OF THE THREE ROUNDS AND NO NEW FINDING IN REVISION 5 ADDS A SCOPE PATH**,
and this is the enumeration rather than an assurance: R2-A's two census occupancies are inside
3-i's listed census file; the two production rustdoc occupancies and the three name-free prose
references are inside `game_state.rs`, path #1 of 3-i's nine; R2-B's `engine.rs:11883` is
unforced (`capture`'s signature does not change) and would still fail at 3-i = 10; R2-C, R2-D,
R2-F and all three round-2 minors are expressional; R2-G's surfaces are phase 4's by §5.4;
§4.1's two newly-named `StackEntryDisplay` test files are test files and unforced;
D-SERDE-SHAPE moves `types.ts`'s edit *shape* and not its membership; **R3-A/D-FENCE-ADMIT is
`game_state.rs` (#1) and `derived_views.rs` (#2) in 3-i — and its (γ) branch edits an impl
already in that file, which the sensitivity table now carries explicitly; R3-E's six prose
occupancies are in `game_state.rs`, `stack.rs`, `planner/mod.rs` and the census, every one
already listed or test-excluded; R3-F is an obligation on `game_state.rs` in 3-iii; R3-B,
R3-C, R3-D and all four minors are expressional.**

**The margin that shrank, named rather than buried:** none did. 3-i's margin went from 3 to 4
in revision 3 (it improved) and has not moved since; 3-i's closure argument — revision 3's
named weakest link — is four layers deep with a command per layer (§5.6); and **phase 4's
margin only widens under §1.1.** **Revision 5's weakest link is elsewhere; see §15.**
---

## §9. REVISION 2's DISPOSITION MAP — CARRIED

The round-1 reviewer audited revision 2 §9 against `phase-3-plan-review-round-1` and found it
**COMPLETE — B1–B5, M1–M10, F2–F5 all present, nothing silently dropped.** Round 2 re-audited
revision 3's carriage of it and found that map complete too; round 3 re-audited revision 4's and
found the same. That text is **carried by reference and is not superseded**, except where this
table names a change. Nothing here is silent.

| id | disposition in revision 5 |
|---|---|
| **B1** — §(e) population omitted | **UNCHANGED in substance; §2.3's instrument runs and round 3 reproduced every cell.** Per-shape gating attributions unchanged |
| **B2** — T2 internally inconsistent | **UNCHANGED.** §1 carries both figures (17 reading X governing, 12 reading Y refused); the plan's F1 trigger stays **withdrawn** |
| **B3** — 35 rows vs 5 units, 22 unattributed | **UNCHANGED**, and extended: every row is attributed to **one** landing phase in §5.3/§6.3/§7.3, including revision 3's five added rows, revision 4's **V-SERDE-SHAPE**, and revision 5's **V-FENCE-ADMIT** and **V-PROSE-ii** |
| **B4** — `#[serde(default)]` live at `derived_views.rs:133-134` | **SUBSUMED INTO D-SERDE-SHAPE and still landing in 3-i, now as V-SERDE-SHAPE; round 3 ruled the subsumption GENUINE.** Verified again: `#[serde(default)]` / `pub controller: PlayerId` at `:133-134`, and it is the struct's **only** bare `default` (command in §5.1). The fence's `controller` (`:21353`) carries **no** such attribute, so the two surfaces genuinely differ — **and revision 5 draws the consequence revision 4 did not: the difference is not merely descriptive, it is why the fence owes its own decision (D-FENCE-ADMIT, R3-A).** The correction stands: the decode change from `PlayerId(0)` to `None` for a missing key is caused by the **type widening**, not by deleting the attribute |
| **B5** — wrong pinned serde version | **UNCHANGED.** The lock pins **serde 1.0.228**; F6's 1.0.229 is corrected. The conclusion survives on the round-1 reviewer's byte-identity diff of `missing_field`, which I did **not** re-run and **label borrowed at this point of use** (§(zz.4)). **Revision 5 needs one FEWER borrowed serde fact than revision 4 did**: both the `null`-emission fact **and** the missing-`Option<T>`⇒`None` fact are pinned by this repository's own test prose (`deterministic_game_state_serde.rs:2725` and `:2732`), so D-SERDE-SHAPE and D-FENCE-ADMIT both rest on in-repo measurements rather than on serde semantics. Round 3 made the same labelling judgement independently |
| **M1** — `phase-2-phase-matrix` row 3 never cited | **UNCHANGED.** Row 3 → **phase 3-ii**, satisfied by the paired `StackEntry::combat_damage(..).by_default_controller() == None` / `StackEntry::new(..).by_default_controller() == Some(seat)` assertion plus V-R2, V-RT1 and V-PUSH. Rows 1 and 2 remain `DEFERRED(phase 4)`. **No sub-phase's matrix is empty**; 3-i's row gains a second seam (*a hand-maintained artifact whose authored source changed and which nothing instruments*) whose hostile fixtures are §4.1's reverse sweep and §5.6's four closure commands |
| **M2** — "seven arms" wrong in noun and number | **UNCHANGED in substance, EXTENDED by R3-E.** `term_3_head_defects` is **one** arm; measured at `:3507-3522`, it checks three tokens on a `CTRL read 3 ` head — `→`, `SHOW absence`, `phase 3` — with the phase check `if !head.contains("phase 3")` at `:3518`. The 10 tags occupy **7 files across 3** of the 4 walked roots (`crates/phase-ai/src` holds **zero**), and those 7 files are **exactly** 3-i's seven destination files; rounds 2 and 3 reproduced all of it. Regenerating command: `git grep -n "CTRL read 3 " -- crates/engine/src crates/phase-ai/src crates/manabrew-compat/src crates/phase-llm/src`. Durable obligation: *every term-3 tag keeps all three tokens, with its tense corrected* — satisfied by the sub-phase names **containing** `phase 3` (§4). **What that obligation does NOT cover, and R3-E is right that nothing did: the arrow-target TYPE SPELLING.** Two tags name a type 3-i's own widening re-types — `stack.rs:450-451` (`→ ResolvedStackPushReplayInvariantError::UnknownController(PlayerId)`) and `game_state.rs:21501-21502` (`→ StackResolutionEntryFence.controller: PlayerId`) — and the census's three-token check is blind to both. **V-CENSUS-i now carries the spelling obligation** (§5.3). `stack.rs` also spells the phase token `Widens in phase 3` with a capital W; a tense-correcting executor must not lose the token there |
| **M3** — "all four `StackEntryKind` values" wrong | **UNCHANGED.** `StackEntryKind` is declared at `game_state.rs:22231` with **five** variants; `derived_views.rs`'s `let kinds = [...]` holds **five elements covering four**, with `Spell` **twice** and `TriggeredAbility` **absent**. The adjacent trap stands: `game_state.rs:21373` declares a *different* five-variant enum, `StackResolutionEntryProvenance` (re-read by me at `:21369-21375`, and again this revision while reading the fence). The decision (leave the site on `StackEntry::new`) is unaffected; the durable form is the regenerating command plus the declaration symbol, not "all four" |
| **M4** — F3's substitute mutation reds a pre-existing test | **UNCHANGED. LANDS IN 3-iii.** V-R1F's own fixture must set `cast_controller ≠ controller` |
| **M5** — V-1b-A's paired positive needs two fixture exclusions | **UNCHANGED. LANDS IN 3-iii.** Both are fixture facts the row pins |
| **M6** — D-INSTR is a fifth option | **UNCHANGED. LANDS IN 3-ii as a charter-level obligation.** §(a) enumerates **four** options and says *"Phase 3's plan picks"*; D-INSTR is a **fifth** and 3-ii's plan must label it as such with its argument. The member's rustdoc already carries `DEFERRED(phase 3)`, so this is inherited work; its landing phase is now **3-ii**, which the rustdoc edit must say — **and that rustdoc is the one carrying the two bridge cross-references V-DEST adjudicates, so the two edits must be sequenced, not merged. Revision 5 adds a third item to that sequence: V-PROSE-ii's `planner/mod.rs:3050` divergence statement, which names the same reader as its instrument** |
| **M7** — the "three sites" handover is phase 2's commit message | **UNCHANGED.** F4 is a correction to a phase-2 commit-message claim, not a deviation from frozen charter prose, and needs no charter ratification. Phase 2's artifact is **not** amended: a message-only amend would change `PHASE_3_BASE`'s SHA, pinned here, in the branch name and in the `phase-fit` ledger. The conclusion holds on blast radius, the correct-with-attribution convention, and acceptance — **not** on tree identity, which argues the opposite |
| **M8** — coordinate drift | **UNCHANGED, and promoted to a standing rule binding all three sub-phases: name by symbol + enclosing function + regenerating command, never by line.** Revision 5 applies it to itself throughout §2.2, §2.3, §3, §4.1, §5.1, §5.3's V-DEST and §5.6 — **and all three rounds correctly turned it back on their predecessor** (R2-C's non-running awk, R2-A's prose count, R3-B's assembled 17, R3-D's transcribed member list). **Revision 5's extension, which is round 3's instruction: the rule now binds FIGURES and MEMBER LISTS, not only coordinates.** Every enumeration in this document is keyed to a command (§14.1 audits the list). **And one more axis the rule did not cover until §0.1: a quotation from a per-checkout file names the CHECKOUT as well as the line** |
| **M9** — §(c)'s carried prose-keyed site silently consumed | **UNCHANGED. LANDS IN 3-i, explicitly** — and **its device is now applied four times more**: to `game_state.rs:22043`'s relocated `E0308` measurement, to census `:84`'s companion count (§5.3/V-DEST), and to **V-PROSE-ii's four instrument-reader prose claims** (§6.3, §17/R3-E). 3-i's plan must say whether the projection collapse's deletion of `derived_views.rs:2801-2823` **closes** the carried item or relocates it, and must not consume it in silence. My reading, offered not imposed: the deletion closes it, because the protection the item wanted was against a prose key going stale and a deleted prose key cannot. But the `clippy::unnecessary_option_map_or_else` **measurement** inside that block is independently valuable and should be **relocated** to `announcement_window_controller`'s surviving comment rather than deleted with the arm. **M9 is now the document's general device for a claim whose referent a phase removes, and R3-E is the finding that showed the device was owed in four more places than it was applied** |
| **M10** — Step 9b unforced and out-of-bounds-adjacent | **UNCHANGED in substance, and it is the MODEL for M-A, V-DEST's edit/leave principle, and V-PROSE-ii.** Removing the two `EXEMPT_DEFINING_MODULE` entries is compiler-**adjacent** but not compiler-forced; the warrant is that they are **orphan adjudications of functions that no longer exist**. Representation entry → **3-i**; instrument entry → **3-ii**. **The parallel it already contained: census `:84`'s roster splits across the same two sub-phases for the same reason — and so do the prose claims, two of which (`stack.rs:450-451`, `game_state.rs:21501-21502`) fall in 3-i and four (`census:858`, `census:914`, `planner/mod.rs:3050`, `:3112`) in 3-ii, by exactly which sub-phase removes their referent** |
| **F2** | **UNCHANGED. CARRIED SETTLED into 3-iii, with M5.** The repaired leg: a controllerless top grants no standing pass, so the auto-pass session breaks; paired on the same board with the player's own top, which grants a pass and does not break. The prescribed mutation reds **both** legs, so it is strictly sharper than the plan claimed. The site is **not** reclassified |
| **F3** | **UNCHANGED. CARRIED SETTLED into 3-iii, with M4, on the harness ground.** `pending_spell_resolution_snapshot` is a private free fn reachable only through `resolve_top` — i.e. only through the cast pipeline the row's harness forbids — so the chartered mutation is **not on the row's execution path at all**. Recorded as `UNAVAILABLE(not on the row's harnessed execution path)` |
| **F4** | **UNCHANGED. CARRIED SETTLED into 3-ii as a measurement**, five construction sites, exhaustive. Regenerating command: `git grep -n "StackEntryKind::CombatDamage {" -- crates client`, brace-terminated lines only. §14-equivalent handover names all five, not only the three survivors |
| **F5** | **CARRIED SETTLED WITH MODIFICATION into 3-ii** (mechanism) **and 3-iii** (further rows) — **and its final sentence is CORRECTED by M-A.** Premises re-verified: `PUSH_AUTHORITY_NEEDLES == &["StackEntry::combat_damage("]` (`:763`), `CONTROLLERLESS_PUSH_AUTHORITIES == &[]` (`:759`). Required modification carried: key `CONTROLLERLESS_FIXTURE_AUTHORITIES` on **file + enclosing function** and carry the **declared occurrence count**, because `push_occupancy_is_undeclared` keys on the **file alone**. Guard 2's fail-open named (§7.5); guard 3 and the disjointness assertion stay. **Revision 5 adds the WRITE-key sibling of guard 2's note, which F5 never had: §7.5's `kind-warranted-write` obligation on V-WA's new site (§17/R3-F)** |

---

## §10. DISPOSITION OF ROUND 1's EIGHT FINDINGS — CARRIED, rounds 2 and 3 found this map complete

**B-A — the TS wire mirror is attributed to no sub-phase. REPAIRED by stating an attribution
rule rather than by moving one file.** `types.ts:2245-2250` is
`export interface StackEntry { id; source_id; controller: PlayerId; kind }` — the **wire**
mirror, required and non-nullable; `:2309-2312` is `controller?: PlayerId` on
`StackEntryDisplay` — the **display** mirror. Revision 2 attributed `types.ts` to 3-i scoped to
the display mirror, and §5.6's closure named only `StackEntryDisplay.controller`'s chain. **No
sub-phase named the wire mirror.** Repaired at §4.1 (R1, R2, the member-keyed closure sweep),
§6.2 (wire mirror + `cardFlightSpecs.ts` + `StackEntry.tsx` → 3-ii), §6.5 (the false sentence
withdrawn), §2.1 (root cause: `tsc` instruments consumers, nothing instruments mirrors).
**Round 2 verified the forced error from the same three declarations and confirmed it is the
only one; round 3 re-read all three.** Revision 4 changed only R1's label (R2-D) and
strengthened the closure command; **revision 5 adds the full path of `damageCause.ts`, which
sits in a different tree from its two siblings (minor 4).**

**Why `StackEntry.tsx` moves too, which is more than the finding asked for and is stated as my
own judgement:** B-B's repair alone would leave the component's guard in 3-i **unforced and
untested** — `??` absorbs `null`, and no `null` reaches any mirror in 3-i because both
accessors are total. Its only stated warrant in revision 2 (*"the badge guard is what makes the
mirror's `null` renderable"*) is **false in 3-i**. An edit that is unforced *and* whose warrant
is false is strictly worse than M-A's case, so M-A's own lesson applies.
**T2 consequence, stated loudly rather than buried: 3-i 10 → 9, 3-ii 5 → 8.** §8's sensitivity
table checks seven arrangements; **none re-fires.**

**B-B — V-R2F's testability premise is measurably false. REPAIRED by relocating the row to
3-ii.** `StackEntry.controller` is required `PlayerId`, so `Partial<StackEntry>` yields
`controller?: PlayerId` = `PlayerId | undefined` — **never `null`** under `"strict": true`;
`client/src/test/factories/gameStateFactory.ts:884-888` is
`buildStackEntry(overrides: Partial<StackEntry>)`; and the prop 3-i widens is `details`
(`StackEntryDisplay`, declared `StackEntry.tsx:64`), not `entry`. Worse than untestable: with
`:210` left as-is, `details.controller = null` makes `??` fall through to `entry.controller` — a
non-null seat in 3-i — so the row's assertion would **fail**, not pass vacuously. Repaired at
§5.3 and §6.3. Carried forward in the revision's favour: the `??` is architecturally sound once
both limbs are nullable, because `derived_views.rs:2865`'s `announcement_window_controller`
falls back to `entry.by_default_controller()` itself, so the limbs cannot disagree in the absent
direction — **the Entry 238 §D hazard is latent-and-unreachable in 3-i and goes live only if the
wire mirror is never widened, i.e. it IS B-A, not a second defect.** §6.3 nonetheless forbids
reusing the `??` for semantic absence.

**B-C — the census prescription states a test the census disclaims, and the encoded value is
never named. REPAIRED on both halves.** (a) §5.5 states the arm's **actual** test (chained
expression, not line; reds when it cannot locate the boundary). (b) §5.1 names the value **`""`**
on the warrant three lines below the destination. **Round 2 verified every ground of both
halves verbatim, including `FORBIDDEN` at `:2477`, the chained-expression doctrine at
`:3270-3283`, the *"THIS ARM ALSO REDS WHEN IT CANNOT SEE A CHAIN'S END"* clause at `:3289-3296`,
and the manabrew `""` warrant at `:3599-3605`.** Revision 4 added the explicit statement of the
existence proof's LIMIT (§5.5): sound on the token class, unproven on the truncation class.
**Revision 5 adds the interaction minor 2 exposed: `""` is the spelling B-C warrants AND it
failed revision 4's own D-ABSENT-PROPERTY predicate as stated — which is why that predicate is
restated as the property it was meant to express (§5.1).**

**M-A — §9/F5's warrant for the `READER_NEEDLES` narrowing is mechanically false. REPAIRED by
withdrawing the carve-out's premise and supplying a real warrant.** Census `:980-992` is string
literals; deleting a function cannot break a string literal. **So both of 3-i's
census-constant edits are unforced**, and F5's *"which is compiler-forced"* is withdrawn. The
replacement warrant, in M10's form: after the deletion the needle is an **orphan key with no
possible occupancy.** The "unforced" half was re-measured independently — every
`READER_NEEDLES` iteration in the census runs over synthetic `code()` fixtures, so no arm
asserts a live per-needle occupancy (§5.3/V-DEST). **And M-A's residue is R2-A: its
*occupancy characterization* ("4 census string constants") was wrong at two of four, which §2.2
and §5.3 replace with a taxonomy by kind — whose own total was then wrong by one until R3-B,
which is why that total is now CMD-16 and not prose.**

**M-B — §5.3's "the full existing suites pass unchanged in verdict" is refuted by the probe.
REPAIRED by correcting the claim and naming the term-3 rewrite as green-bearing.** The seam probe
redded **4 census arms** of `28779 / 6 / 19`. §5.3 reads **"green after the census's own
in-scope edits."** The term-3 rewrite is **green-bearing**: `term_3_head_defects` reds a
`CTRL read 3 ` head that loses **any** of `→`, `SHOW absence`, or `phase 3`, so the rewrite is
asserted by V-CENSUS-i / -ii / -iii. **The full `28779 / 6 / 19` with its `2 + 4` split is
carried at every point of use (R2-F), which is M-B's own standard applied to §3 — and round 3
confirmed it appears at all four.**

**M-C — §4/§5.1/§5.4 overstate what 3-i does at four of the seven destinations. REPAIRED
by restating the goal and attributing each decision**, with a table naming each decision **and
its binding constraint** — including the one no governing document had named, the fingerprint's
non-collision requirement. **Revision 4 sharpened two of the four from a requirement into a
provable property (R2-E/D-ABSENT-PROPERTY) and added a fifth decision the sweep surfaced
(D-SERDE-SHAPE). Revision 5 adds the sixth and completes the taxonomy's own disjointness error:
`UnknownController` is in BOTH of M-C's two classes (minor 1), and the fence owes a decision of
its own (D-FENCE-ADMIT, R3-A). All three declared types now carry an absence-shape decision; the
asymmetry R3-A blocked on is gone.**

**M-D — §2.3's file count is wrong and the shape table cannot be audited for closure. REPAIRED
by re-measuring every figure and re-expressing the table as a partition.** 231 lines in **85**
files (revision 2's 88 wrong); `== Some(` = **49**, which `phase-3-planner-inputs:281` records as
§(e)'s own **FIRING CONTROL** for that shape, so revision 2's 37 contradicted a
governing-document figure; derived producers = **21**, matching `:282`, the reviewer's 23 being a
path-match artifact on `announcement_trigger_collection.rs`. Structural repair: revision 2
summed counts over **overlapping** classes, which §(zz.3) forbids by name. **Round 2 reproduced
231/85 and the substance; revision 4 completed the auditability half with a classifier that runs
and withdrew the vacuous sum-to-231 check (R2-C); and ROUND 3 RE-RAN THAT CLASSIFIER AND
REPRODUCED ALL NINE CELLS — which is the first time any cell in this run reproduced across two
runs, and the evidence that publishing the predicate rather than the figure was the right
repair.**

**M-E — §12's E1 finding carries a wrong figure and misses two thirds of the occurrences.
REPAIRED**: in `phase-3-plan` the ASCII-hyphen `603.7d-g` occurs **twice** (`:259`, `:267`) and
the **en-dash** `603.7d–g` **four more** times (`:149`, `:190`, `:206`, `:239`) — **six, two
spellings**. The standing rule is widened to **both** forms. Rounds 2 and 3 both verified all six
locations and both spellings exactly.

---

## §11. PHASE 4 — HOW ITS ENTRY IS RE-SCOPED

**Phase 4's goal, scope rule, claims, verification plan and out-of-bounds list are UNCHANGED. No
scope path moves, so its phase-fit cell stays T1 = 4 / T2 = 8 / conjunction fails** — and §1.1
records that a non-governing reading of the counting rule would make that T2 **3**, which fails
more comfortably still. Seven changes to its *inputs*, all handover re-expressions:

1. **Base.** Phase 4's base becomes **phase 3-iii's accepted candidate**.
2. **Claim 2's input set.** Phase 4's claim 2 requires *"phase 3's **three landed claims read together**, not claim 1 alone"*. Those claims now land across **two** sub-phases: claim 1's **destination** half in **3-i**, and claims 1 (`StackEntry`), 2, 6 and 7 in **3-ii**. **Phase 4 must read both sub-phases' landed tests, not one phase's.** The adjudication — emission bump versus pre-emptive/acceptance-widening bump — remains phase 4's, and phase 4 *"does not silently write the matrix's stated reason if its own measurement contradicts it."*
3. **Claim 2's conditional branch is resolvable earlier.** Phase 4's restore row has no subject if phase 3's claim 2 measures that the key stayed **required**. That measurement lands in **3-ii** (V-C2/V-C2-TEST), so phase 4 inherits a settled answer instead of a conditional. Phase 4 must still read the landed test, not this sentence.
4. **The maintainer-simulation inheritance chain.** Phase 4 inherits `phase-2-phase-matrix` rows **1 and 2** unchanged (`DEFERRED(phase 4)`, neither foreclosed), **plus** 3-ii's record that row **3** is satisfied, **plus** 3-ii's handover of the three surviving controllered combat-damage fixtures (named by symbol with the regenerating command, per F4), **plus** 3-ii's `CONTROLLERLESS_FIXTURE_AUTHORITIES` with its named fail-open residual — which **3c must not mistake for the production roster.**
5. **The four rendered-absence spellings and the TWO serde absence shapes.** Phase 4 inherits the four spellings declared in 3-i and asserted in 3-ii (§5.1), because `PROTOCOL_VERSION` / Bump #1 is phase 4's and the manabrew `""` encoding is a **protocol-visible** choice. Phase 4 must read the landed V-C5, V-ABSENT-SPELL, **V-SERDE-SHAPE and V-FENCE-ADMIT** rows before adjudicating the bump, and **must not re-decide** the encoding (3-i owns it on §5.1's warrant) or the display field's absence shape (3-i owns it on the struct's own convention). **The fence's absence shape is different in kind and revision 5 says so: 3-i decides the shape, phase 4 owns the ENFORCING gate** (§5.1/D-FENCE-ADMIT), so phase 4 may not treat the shape as open and may not treat the gate as closed.
6. **The protocol-surface ledger obligation, which is R2-G's measured consequence.** Phase 4's bump adjudication must land a declaration in **both** hand-maintained protocol-surface registries this repository keeps, because neither is instrumented against a Rust type's shape change and §5.6's fourth closure term names them:
   - `protocol/baseline.json` + the `protocol/changes/` directory — **80 records at this base** (re-measured by me: `ls protocol/changes/*.json | wc -l` → 80), of which **exactly one names `StackEntryDisplay`** (`e1e92950-5822-48cf-a67a-6e63448cdd68.json`, surfaces `["full","lobby","wire"]`) and **that record's subject is the display-only *printing* sidecar, not `controller`** (§16/R2-G). **No record in the ledger declares `controller` on `StackEntryDisplay` or on `StackEntry`**, and `baseline.json` names no `StackEntry*` type at all. Round 3 independently re-measured every one of these and confirmed them.
   - `client/src/network/protocol.ts`'s version-history block — **this is where `controller`'s addition to `StackEntryDisplay` actually is on the record**, at `:520` under protocol version entry 48: *"#8332 added slots/slot_pools to WaitingFor.RetargetChoice and **controller to StackEntryDisplay** (optional, so an old peer decodes and then misrenders)."* The same class of event is narrated again in `crates/lobby-broker/src/protocol.rs:903`.
   **So phase 4 is not appending beside an existing `controller` record in the JSON ledger — there is none. It is landing the first one**, for a member whose original addition the JSON ledger never recorded, and it should say so rather than discover it. **Scope-entry form: the directory `protocol/changes/`, not a glob** (minor 4).
7. **NEW IN REVISION 5 — the protocol-version T2 exclusion, which phase 4 must COMPUTE WITH
   rather than discover (§0.1, §1.1).** The copy of `.claude/skills/engine-implementer/SKILL.md`
   in **this worktree** excludes protocol-version surfaces from T2 outright; the copy in the
   **main checkout** does not; and **round 13, which governs this run, carries neither that
   clause nor the "six" the other copy carries.** Five of phase 4's eight scope paths are
   protocol-version surfaces, and so are both registries item 6 adds, so **phase 4's T2 is 8
   under round 13 and 3 under the worktree's skill copy, with T1 = 4 and the conjunction failing
   under both** (§1.1's classification table). **Phase 4's obligation is therefore to state which
   authority it counted under, not to re-adjudicate**: the exclusion can only lower a count, so
   no reading of it can fire a trigger, and §1.1 settles the arithmetic so phase 4 inherits a
   figure rather than a question. **No phase-3 figure moves** — no protocol-version surface is in
   any phase-3 scope, because §5.4 defers every protocol surface here.

One seam note for phase 4: `crates/engine/src/types/resolved_commands.rs` is in both 3-i's scope
(a payload widening of `UnknownController` plus its `#[error]` template) and phase 4's (one *new*
replay-invariant error variant, which phase 4's claim 5 routes through `/add-engine-variant` with
`cargo engine-inventory` run once under the lock). Different edits; no conflict.

---

## §12. REVISION ITEMS THAT ONLY A REVISION COULD AUTHORIZE — CARRIED UNCHANGED

Revision 2 §11's two items are carried **unchanged**; the round-1 review audited Item 2's decline
and found **the warrant HOLDS**, and rounds 2 and 3 did not disturb it.

**Item 1 — an additive arm asserting the declared occurrence count per `EXEMPT_DEFINING_MODULE`
entry. IN SCOPE, attributed to phase 3-ii, as one change with F5's granularity fix.** Needs **no**
revision authority: it revises no existing classification, adds no roster entry, touches no
receiver set, and the census is a committed product test. The corrected diagnosis is carried: the
raw write at `game_state.rs:22118` **is** seen by the census, via the defining-module key whose
receiver set **does** include `self` (`:1321`, with the point stated in-code at `:1302`), and it
escapes through `EXEMPT_DEFINING_MODULE`'s keying on the **enclosing function name** (`:797-812`,
consumed at `:1866`).

**An interaction V-DEST makes live.** Item 1's arm asserts a **declared occurrence count per
exempt entry**, and 3-i **removes** the bridge's entry (`:808`) while 3-ii removes the
instrument's. Since 3-i removes the entry and the function body in the same sub-phase, there is
no window in which the arm would face an entry whose function is gone — **but the ordering is
load-bearing and 3-ii's plan must not land Item 1's arm against a roster it has not re-read.**
Recorded so the sequencing is a decision rather than a discovery.

**Item 2 — re-keying `EXEMPT_DEFINING_MODULE`, or changing the writer key's receiver set.
DECLINED, and the warrant for declining is that Item 1 closes the hole.** The occurrence-count
arm reds a second raw write inside any exempt body, so **the out-of-bounds act buys nothing the
in-bounds act does not already buy**, and `:2451-2456` governs by default. The round-1 reviewer
independently tested the apparent tension with the census's twice-stated rule against planting
cardinalities (`:793-796`, `:1305-1312`) and found it does **not** bite — that rule targets
*unasserted prose* counts, and `FIVE_K_CALLER_COMPOSED` (`:719-745`) is existing art for a
declared, asserted count in this very file. **This is a decision, not an omission** —
re-openable as a one-item revision against this section.

**One further out-of-bounds act the split creates, carried and still binding.** Round 13's
phase-3 out-of-bounds list ends *"any change to phase 1's narrowing vocabulary or to a site's
classification — this phase **proves** the vocabulary and does not revise it. A term that proves
wrong here is a decision revision against phase 1, not a phase-3 edit."* The split distributes
that prohibition across three sub-phases and **it binds all three identically.** 3-iii is the
sub-phase most likely to find a term that proves wrong; if it does, **the route is a decision
revision against phase 1 — an ACCEPTED phase — so the finding becomes a later fix phase whose
scope overlaps phase 1's files, and never a rework of phase 1 in place.** F2 and F3 are the
existing art: both are refutations of the charter's *verification prose*, not of a term, which is
why they were repairable inside the phase.

**A note on what V-DEST's `:84` edit is NOT, which now covers V-PROSE-ii too.** Dropping one
name from the census's module-doc roster, re-deriving its companion count, and correcting a prose
claim whose referent a sub-phase deletes are **not** changes to a site's classification and
**not** changes to the vocabulary: each is a *statement about* the code, and the sub-phase
changes what the statement is about. **V-PROSE-ii's four claims are in exactly this category** —
`census:858`/`:914` narrate phase 1's routing *history*, and `planner/mod.rs:3050`/`:3112`
describe a test's own instrument; none classifies a site, and `:3112` explicitly anticipates
*"the next certain arrival is PHASE 3's WIDENING"*, so correcting it is executing a plan the code
already wrote. If a future reader reads any of these edits as reclassifying a site, the ground to
cite is this paragraph.

---

## §13. ERRORS AND CORRECTIONS

### The live E1 violation in the draft plan — figure corrected (M-E)

**The plan's new constructor rustdoc and its prose write a `CR 603.7` range the Comprehensive
Rules do not contain, SIX times in TWO spellings**, and revision 2's §12 reported four in one
spelling. Measured in `phase-3-plan`:

- **ASCII hyphen `603.7d-g`: 2 occurrences**, `:259` and `:267`, both inside the new constructor's rustdoc.
- **En dash `603.7d–g`: 4 occurrences**, `:149`, `:190`, `:206`, `:239`, all in plan prose.

**Errata E1 is authoritative and the governing spelling is `CR 603.7d-f`.** Verified in this
worktree's rules copy (md5 `89cb0227…`):

- `grep -oE "603\.7[a-z]*[–-][a-z]" docs/MagicCompRules.txt | sort | uniq -c` returns **6 occurrences, all `603.7d–f`**, and **no other 603.7 range**.
- The governing sentence is the **closing sentence of CR 113.8**, verbatim: *"To determine the controller of a delayed triggered ability, see rules 603.7d–f."*
- **The code is currently clean:** `git grep -c "603\.7d-g" -- crates` returns no match; `603.7d-f` appears **35 times across 7 files**. Phase 1 round 11 swept them, and E1 exists because that sweep was scoped to the repo while the charter is a run artifact.
- E1 names `phase-charter-round-13:2398` — **inside phase 3's own Goal** — as one of the four wrong citations, so the plan inherited the defect from the charter prose E1 corrects.

**Standing rule, binding on all three sub-phases: every new CR 603.7 citation is spelled
`CR 603.7d-f` with the ASCII hyphen, and BOTH the ASCII-hyphen and en-dash forms of any other
range are checked.** E1's trade is carried so nobody re-derives it: **CR 603.7g exists and does
assign a delayed triggered ability's controller** — verified verbatim: *"If a static ability
allows a player to take an action and creates a delayed triggered ability if that player does so,
the source of that delayed triggered ability is the object with that static ability. The
controller of that delayed triggered ability is the same as the controller of that object at the
time the action was taken."* — so `d-f` omits an on-topic subrule; **that omission is WotC's own
in their cross-reference**, and the assertion these citations support does not depend on the
endpoint. Cite what the rules cite. (Bonus support, which round 2 found and round 3 re-verified:
**CR 109.4b independently cites `603.7d–f` too.**)

**A verified-rule-exists check is not a verified-citation check.** The plan's review passed
`603.7d-g` because `603.7g` does exist. **Every CR number below was re-checked as number +
quoted sentence** in this worktree's copy; **round 3 verified every one of them independently
and confirmed the 608.2h correction is right**, and I re-verified the three this revision's new
content leans on (`112.2`, `608.2h`, `400.7`):

| CR | quoted sentence, verbatim from this worktree's copy |
|---|---|
| **112.2** | *"A spell's controller is, by default, the player who put it on the stack. Every spell has a controller."* |
| **113.8** | *"To determine the controller of a delayed triggered ability, see rules 603.7d–f."* (closing sentence) |
| **109.4** | *"Only objects on the stack or on the battlefield have a controller."* |
| **117.3d** | *"If a player has priority and chooses not to take any actions, that player passes."* |
| **608.2h** | *"If **the** effect requires information from a specific object, including the source of the ability itself, the effect uses the current information of that object if it's in the public zone it was expected to be in…"* |
| **613.1b** | *"Layer 2: Control-changing effects are applied."* |
| **400.7** | *"An object that moves from one zone to another becomes a new object with no memory of, or relation to, its previous existence."* (cited by the fence's own rustdoc, which D-FENCE-ADMIT quotes — verified this revision because the new content leans on it) |
| **603.7d / e / f** | each assigns a delayed triggered ability's source and controller by the creating object's kind (spell / activated-or-triggered ability / static-ability replacement effect) |
| **603.7g** | quoted in full above |
| **901.10b** | *"Abilities from phenomena owned by a player who left the game remain on the stack controlled by the new planar controller."* (cited only by existing code, at census `:805`) |

**ONE QUOTE OF REVISION 3's WAS CORRECTED IN REVISION 4 AND STANDS CORRECTED.** Revision 3 §6.5
quoted CR 608.2h as *"If **an** effect requires information from a specific object…"*. The rules
text reads *"If **the** effect requires information from a specific object…"* — the sentence is
the *second* sentence of 608.2h and its subject is the effect named in the first. A one-word
drift inside a quoted sentence is exactly the class this run punishes. **Round 3 re-verified the
correction against the rules text and confirmed it.**

### Corrections to the reviews

1. **Round 1's `.map`/`filter_map`/`collect` figure of 23 is a path-match artifact** and revision 2's 21 is right. See §10/M-D.
2. **M-D's substance is stronger than round 1 stated.** `phase-3-planner-inputs:281` records 49 as §(e)'s own firing control; the governing document already held the answer.
3. **Round 2's "sums to 231 exactly" reproduction confirms nothing** — the sum is an identity of first-match-wins. §2.3. **Round 3 agrees and withdrew it as a check too.**
4. **Round 2's R2-A and the orchestrator's brief both say census `:84`'s identity is *falsified*.** Measured, the **set equation survives** and the **roster plus its companion count** go stale. §5.3/V-DEST states the difference and the narrower edit it implies. **Round 3 confirmed this precision correction and agreed the brief's "falsifies" was one notch too strong.**
5. **Round 2's R2-G mis-identifies the ledger record.** `protocol/changes/e1e92950-…json`'s subject is the display-only **printing** sidecar; `controller`'s addition to `StackEntryDisplay` is recorded in `client/src/network/protocol.ts:520`, not in the JSON ledger at all. §16/R2-G and §11 item 6. **Round 3 re-measured all of it independently and confirmed the orchestrator's own Entry 241 §B paragraph is false.**
6. **Round 2's `StackResolutionEntryFence::capture` enumeration is partial** — five sites named, 24 exist — and its `StackEntryDisplay` consumer sweep named five of seven files. Neither changes a verdict; both are recorded because the finding they support is *"enumerate, don't assert"*, and a partial enumeration makes that case rather than weakening it. §5.6, §4.1.
7. **NEW — Round 3's R3-C is WRONG in its central charge, and the ground is a version skew
   neither document controlled for.** R3-C reports that revision 4's `SKILL.md:56` citation is at
   the wrong coordinate, carries *"an inserted word inside a sentence presented as verbatim"*,
   and is quoted selectively. **The first two halves do not survive:** in the **main checkout's**
   copy the sentence **is** at line 56 and **does** read *"its **six** mirrors add nothing"*
   (§0.1, measured by me in both copies, `cmp` differ at byte 102). Round 3 measured the
   **worktree's** copy, where the same sentence is at `:176` and carries no "six". **There is no
   insertion and no wrong coordinate — there are two files.** **The third half survives and is
   load-bearing**, and it is why §0.1 and §1.1 exist: the worktree's copy carries a
   **protocol-version exclusion** main's copy does not, so quoting the grouping half alone omits
   something real — and the omission is invisible unless you know the copies differ. **The
   repair is therefore not the one R3-C prescribes** (*"fix the coordinate, drop 'six'"*, which
   would introduce the error it alleges) **but to name the copy, quote the worktree's clause in
   full, and record that the citation was never load-bearing because round 13 carries neither
   clause.** §17/R3-C. **This is the run's fourth instance of a true finding with a wrong
   prescription, and the fifth of a quotation whose real defect was its provenance rather than
   its words.**
8. **NEW — Round 3's R3-B figure is right and the bad figure was the orchestrator's too.** The
   17 entered revision 4 from round 2 by way of the orchestrator's brief, carried forward without
   anyone asking for the count directly. Recorded because the instrument lesson, not the figure,
   is the transferable part: **an assembled figure can double-count a member of two classes**
   (§2.2, CMD-16).

### Elsewhere in the governing set — carried

9. **`phase-3-planner-inputs:14-18` states the governing errata set as E1–E7 and is stale on E8** (authorized 2026-11-16). The brief's E1–E8 is correct and governs. Recorded because that same sentence has already cost this run a round once, for the same reason, with E6.
10. **§(e)'s *"the instrument is a build, not a grep"* is false for its own population** and true for the destination population. §2.2 states the two-population form. This distinction **is what made the 3-i seam findable.**
11. **§(e)'s characterization of the 21 producers as a lower bound is true of grep-as-such and not of this population**, every member of which is resolvable by name — **and §2.3 extends the lower-bound caveat to every one of its own nine cells.**
---

## §14. WHAT I MEASURED AND WHAT I DID NOT

### 14.1 THE MEASURED LIST, AUDITED — every enumeration keyed to the command that regenerates it

**This subsection is new, and it exists because round 3's one transferable instruction was that
three of revision 4's errors sat inside §14's MEASURED list itself.** A figure promoted to
MEASURED is a figure a reviewer will trust, so the list is audited item by item against one
standard: **does a command regenerate this, and did I run it?** Where the answer was no, the
item is either re-keyed to a command or demoted.

| enumeration | regenerating command | status in revision 5 |
|---|---|---|
| the bridge's occurrence total | **CMD-16** (§2.2) — `git grep -o … \| wc -l`, asked as a total | **CORRECTED 17 → 16** (R3-B). The 17 was assembled from per-class counts and double-counted `game_state.rs:21505`. **Ran it; 16.** The per-file breakdown is the second half of CMD-16 |
| the bridge's occupancy KINDS | §2.2's table, each member read; **its total now reconciles to CMD-16** | **kept, and reconciled.** Revision 4's table already summed to 16 while its prose said 17; the table was right |
| the 7 forced call sites / 12 live occurrences | V-DEST (a) (§5.3) | kept. **Ran it.** Round 3 re-ran it. Reconciliation to CMD-16 now stated: 12 live + 4 census = 16 |
| the two orphan census keys | V-DEST (b) (§5.3), keyed on enclosing constant by symbol | kept. **Ran it.** Round 3 re-ran it |
| the plant's preservation | V-DEST (c) (§5.3), a **positive** criterion | kept. **Ran it.** Round 3 re-ran it |
| the §(e) population by shape (231 / 85 and nine cells) | §2.3's classifier, **with its class-1 predicate published in pattern form** | kept. **Ran it. ROUND 3 RE-RAN IT AND REPRODUCED ALL NINE CELLS** — the only enumeration in this run that has reproduced across two independent runs, and the evidence that publishing the predicate was the right repair |
| the single assert-class member lacking `Some(` | §2.3's two-stage grep | kept. **Ran it.** Round 3 re-ran it under a third predicate; invariant |
| the 10 `types.ts` controller declarations | §4.1's member-keyed reverse sweep, with its indentation failure mode and its control stated | kept. **Ran it.** Round 3 re-ran it, 10 of 10, member-for-member |
| `StackEntryDisplay`'s Option-bearing siblings | **CMD-OPT** (§5.1) + two controls on the bare `#[serde(default)]` | **CORRECTED** (R3-D): revision 4's hand-written five-member list **omitted `token_image_ref`** and **included `printing`**, which is `DisplayOnly<Option<…>>`. **The command replaces the list. Ran it: 6 Option-bearing fields, 6 of 6 conforming**, and the universal is **stronger** than revision 4 claimed |
| the fence's lack of an `Option` convention | **CMD-FENCE-OPT** (§5.1), **with a paired positive** because a histogram cannot report a zero | **NEW this revision. Ran it: 0 of 7.** This is the measurement that makes D-FENCE-ADMIT a decision 3-i owes rather than a recommendation the charter can make |
| the six `controller: 0` client tokens | §4.1's two-file grep, **with each token's enclosing constructor read** | **CORRECTED** (minor 3): four are `buildStackEntry`, **two are `buildGameObject`**. **Ran it.** Conclusion strengthens — `GameObject.controller` is not widened by phase 3 at all |
| the project's own rendering of the counting rule | §0.1's two-copy measurement + `cmp` | **CORRECTED IN PROVENANCE, NOT IN WORDS** (R3-C): revision 4's quotation was verbatim and at the right line **of the main checkout's copy**; the defect was that no copy was named. **Ran both greps and `cmp`.** Both copies are now quoted with their checkouts, and §1.1 carries the clause the skew hid |
| the 21-member prose layer | §15's bounded command, **and round 3's settler re-run under §2.3's code-half predicate** | **SETTLED, NOT MERELY BOUNDED** (R3-E): round 3 reproduced the 21 under both predicates and **read all 21**. 6 are load-bearing; **all six are named in §5.2, §5.3/V-CENSUS-i, §6.2 and §6.3/V-PROSE-ii.** I re-read all six myself (§14.2) |
| the term-3 tag population | §9/M2's `git grep -n "CTRL read 3 "` over the four walked roots | kept. Rounds 2 and 3 both reproduced 10 tags / 7 files. **Extended: the arrow-target type spelling is now part of the obligation** |
| the write-key arm's admissible tag | §7.5's three symbols — `WRITER_NEEDLE` (`:1020`), `writer_member_defect` (`:3778`), `WRITER_KEY_ADMISSIBLE_TAG` (`:3750`) — read by symbol, not by line | **NEW this revision** (R3-F). Read all three plus the floor comment at `:3831-3840`. **Not run** (§14.2) |
| the 80-record protocol ledger | `ls protocol/changes/*.json \| wc -l`, plus `grep -l` per type name | kept. **Ran it: 80.** Round 3 re-measured the record, its surfaces, its full `reason`, and `baseline.json`'s zero `StackEntry` tokens |
| the `capture` sweep (24 sites) and the single widened-member read | §5.6 term 3's two commands | kept. **Ran them.** Round 3 re-ran both; `game_state.rs:47676` is the one line |
| every CR citation | number + quoted sentence in this worktree's copy (md5 `89cb0227…`), **never a line coordinate** | kept. Round 3 verified every one; I re-verified the three the new content leans on (§13) |
| phase 4's eight scope paths and their exclusion classification | round 13 `:2694-2706`, read, classified against the worktree copy's clause | **NEW this revision** (§1.1). Read both; the arithmetic is stated, not deferred |

**The pattern this audit enforces, stated once:** *a figure is a snapshot; a command is a
measurement.* Revision 4 learned that for closure **terms** and then repeated the error one level
down, in the **member lists** beside them. Revision 5's standard is that **no enumeration appears
in this document without the command that regenerates it**, and the three that failed that
standard (17, the five siblings, the six tokens) are the three round 3 found. **Where only a
figure carries the information it is beside its command; where a snapshot was falsified it is
reformulated, not refreshed.**

### 14.2 MEASURED / BORROWED / UNMEASURED

**MEASURED BY ME, in the worktree at `ce362596`, read-only, zero compiling commands, no cargo
lock:** every §0 identity including the FROZEN/round-5 trap and both input hashes; **both copies
of `.claude/skills/engine-implementer/SKILL.md` with `cmp` between them, the T2 clause quoted
from each with its line and its checkout, and the presence/absence of the protocol-version
exclusion in each asked as a count** (§0.1); round 13 `:2951-2958` verbatim, including that it
carries **neither** "six" **nor** the exclusion; **round 13's phase-4 scope rule read and its
eight production paths classified** (§1.1); **CMD-16's 16 with its per-file breakdown**; the
bridge's occupancy kinds, each read; all three V-DEST commands; the entire §2.3 classifier with
all nine cells and the decision-bearing cell regenerated; §4.1's member-keyed reverse sweep (10)
and the six `controller: 0` tokens **with each one's enclosing constructor read** (four
`buildStackEntry`, two `buildGameObject`); `git ls-files` for `damageCause.ts` (→
`client/src/animation/damageCause.ts`, **not** under `cardVfx/`) and for `cardFlightSpecs.ts`
(→ `client/src/components/animation/cardVfx/cardFlightSpecs.ts`); **CMD-OPT's six
Option-bearing `StackEntryDisplay` fields with their attributes, the unique bare
`#[serde(default)]` on `controller`, and `source_name`/`kind_label` carrying no attribute at
all**; **the fence's full struct body** (`#[serde(remote = "Self")]` at `:21349`, `controller:
PlayerId` at `:21353`, **no** serde attribute on `entry_id`/`source_id`/`controller`/`provenance`),
**its custom `Deserialize` at `:21417-21425` read in full — it delegates to the derived impl and
then normalizes PINS ONLY, so it does not re-check `controller`'s presence**, **CMD-FENCE-OPT's
0-of-7 with its paired positive**, `PersistedGameState`'s raw/trusted dispatch at `:16625-16642`,
and the ambiguous/forged refusal assertions at `:47776-47788`; **that NO test pins the fence's
required-`controller` refusal — asked as an absence, and the two `"controller"`-keyed hits in
`crates/engine` are both `zones.rs` zone-change-journal tests (`:7630`, `:7665`), read**;
`deterministic_game_state_serde.rs:2725`'s `"active_player_req": null` prose **and `:2732`'s
*"serde resolves a missing `Option<T>` to `None` regardless"***, both verbatim;
`ResolvedStackPushReplayInvariantError`'s derive list (`Debug, Clone, PartialEq, Eq,
thiserror::Error` — **no serde**) and `UnknownController`'s `#[error("… unknown controller
{0:?}")]` template; **all six of R3-E's load-bearing prose occupancies read individually** —
`stack.rs:450-451`'s and `game_state.rs:21501-21502`'s term-3 arrow-target type spellings,
`census:858`, `census:914`, `planner/mod.rs:3050` (*"THE ONE DIVERGENCE … through
`StackEntry::controller_for_unwidened_instrument()`"*) and `planner/mod.rs:3112` (which itself
names *"the next certain arrival is PHASE 3's WIDENING"*); **the write-key arm's three symbols
and its floor comment** — `WRITER_NEEDLE = ".replace_controller("` (`:1020`),
`writer_member_defect` (`:3778`, `None => NoClassification`),
`WRITER_KEY_ADMISSIBLE_TAG = "CTRL write kind-warranted-write"` (`:3750`), and `:3831-3840`'s
*"the GROWING direction is covered by the verdict itself"*; the **80**-record ledger by `ls`;
the `capture` sweep and the single widened-member read at `game_state.rs:47676`;
`cr733_resolved_stack_push.rs`'s guard at `:146-150` and its `matches!` pattern binding at
`:244-250`; `controlled_by_other_seat` at `game_state.rs:22167`; the `FORBIDDEN` constant,
`READER_NEEDLES`, `PUSH_AUTHORITY_NEEDLES`, `CONTROLLERLESS_PUSH_AUTHORITIES`,
`term_3_head_defects`'s three token checks and the chained-expression doctrine; **the three CR
citations the new content leans on as number + quoted sentence** (`112.2`, `608.2h` with its
*"the"*, `400.7`).

**BORROWED AND LABELLED AT THIS POINT OF USE, not re-measured** (§(zz.4), which warns that *"the
borrowed measurement is disproportionately likely to be the one whose scope does not match
yours"*):

- **ROUND 3's measurements for R3-E and R3-F**, which the orchestrator's brief labels as resting
  on the reviewer's measurement rather than on its own verification. **I reduced this borrowing
  rather than carrying it:** I re-read **all six** of R3-E's load-bearing occupancies myself
  (above), and I read **all three symbols plus the floor comment** behind R3-F myself. **What I
  did not re-run is round 3's 21-member bound itself** (the two sweeps that produced 21 under two
  predicates, and its reading of the 15 inert members) — I accept those, labelled, and nothing in
  this revision turns on the inert 15 beyond their non-attribution.
- `StackEntry = 408 B` (orchestrator) — **no decision here depends on it**, and the `344` table
  row is cross-platform *and* flagged not-re-measured, so the delta's cause is unattributed by
  anyone.
- the byte-identity of serde's `missing_field` across 1.0.228 and 1.0.229 (round 1's reviewer).
- `#[serde(transparent)]` on `PlayerId` as a *serde-version* fact (the `transparent` consequence
  is a type fact and is not borrowed).
- the census's 14 arms and the existing `elimination` tests passing at this HEAD.
- the test classification of the four non-`engine.rs` `capture` sites round 2 examined (module
  closing braces not traced; **not decision-bearing**, because `capture`'s signature does not
  change).
- **the 3-i seam's green tree** — Entry 238 §A's verified half is the build log, the test
  accounting `28779 / 6 / 19`, `tsc` exit 0, the destination grep and the revert; that the green
  came from the specific destination edit set described is the **executor's testimony**; and that
  the 4 census reds were 3 cosmetic + 1 substantive (the edits were reverted, so irreproducible).
  **Not re-probed, by instruction, by revision 4, by round 3 or by me.**
- **that `every_writer_key_member_goes_through_the_authority` would actually RED on an untagged
  new write site.** I read the arm, `writer_member_defect`'s `None => NoClassification`, the
  admissible-tag constant and the floor's own comment stating that the growing direction is
  covered by the verdict — **I did not run it.** Round 3 labelled this the same way. **It is the
  one place in §7.5 where the obligation rests on reading rather than on execution**, and §15
  says what I did about that.

**NOT MEASURED AND NOT KNOWABLE WITHOUT A BUILD — each named and left unrun. I did not claim the
cargo lock and ran no compiling cargo command; the orchestrator owns lock acquisition.**

| probe | why it matters | sub-phase | my recommendation |
|---|---|---|---|
| restricted `cargo test -p phase-engine --no-fail-fast` on the census target | **The one question round 2 named as needing a build, and the only one; round 3 confirms none of its six findings turns on it.** Whether the `match … None => String::new()` manabrew spelling greens `no_reader_line_totals_the_option_into_a_seat`'s **truncation** class — the `FORBIDDEN`-token half is proven by construction (§5.5) and `expression_end`'s literal-blindness is deferred out of this run by §7.4. **`--no-fail-fast` is required**: plain `cargo test -p phase-engine` fail-fasts after `--lib` and surfaces only one of the two known card-data failures. Expect `2` pre-existing card-data failures. **This run would ALSO settle §7.5's one borrowed fact** (that the write-key arm reds on an untagged member), if 3-iii's plan adds a deliberately untagged site as a throwaway probe — which is why I name the pairing rather than leaving two separate unrun questions | 3-i (+ a 3-iii pairing) | **run at 3-i's gate; NOT required to accept this revision** |
| `pnpm --dir client run type-check` after 3-i's nine paths land | Cheapest decision-bearing probe this run has: no cargo lock, no Rust build. It **confirms rather than discovers** — D-SERDE-SHAPE's mirror branch is settled by reading, and §15's third-layer question is answered | 3-i | 3-i's gate |
| `pnpm --dir client run type-check` after 3-ii's three client paths land | B-A's forced error is a strict-mode assignability fact readable from three declarations, so this **confirms** rather than discovers | 3-ii | 3-ii's gate |
| `size_of::<StackEntry>()` before/after pair | claim 6's own measurement. **Not a gate input** — claim 6 moves no T2 figure. The `-Zprint-type-sizes` leg changes `RUSTFLAGS` and invalidates every fingerprint in the warm target dir, so it is a decision taken knowingly; the cheap `size_of` pair is the authoritative input to the edit rule | 3-ii | 3-ii's gate |
| the nine-cell M1–M3 per-key census sharpness procedure | charter `:2658-2660` requires the census *"still sharp under M1–M3 on **each** of its three keys"*. ~1h38m per phase 2's record | 3-ii, 3-iii | each gate |
| a forged fence payload with `controller` deleted, decoded | **D-FENCE-ADMIT's own assertion** (V-FENCE-ADMIT). Not a charter-acceptance input — the admission change is derivable from the struct body, the delegating `Deserialize` and `:2732`'s in-repo pin, all three read — but it is the row that pins whichever branch 3-i chooses, and **no existing test covers it** | 3-i | 3-i's gate |
| `cargo engine-inventory` | only to complete `/add-engine-variant`'s paper trail. **Not load-bearing**: no sub-phase adds an enum variant (3-i widens an existing variant's payload; 3-ii adds an associated function and widens field types), so the gate has no subject. `data/engine-inventory.json` is gitignored and its contents at this base are a stated **cannot-answer** | 3-ii | optional |
| the B4 `#[serde(default)]` probe | **DOWNGRADED in revision 4 and still downgraded.** D-SERDE-SHAPE makes the decision from the struct's own convention (CMD-OPT, 6 of 6) and pins the `null`-vs-absent fact on this repository's own test prose, so the probe confirms the chosen branch's wire shape, which V-C1 and V-SERDE-SHAPE assert anyway | 3-i | fold into 3-i's gate |
| the 3-i seam compile | **SETTLED GREEN by probe** (Entry 238). **Do not re-run it** | — | — |
| PR-2 (F2) and PR-3 (F3) | **moot for ratification** — F2 settled by the match arms plus the auto-pass mapping, F3 by harness non-reachability, which no mutation run could strengthen | — | — |
| baseline suite | **discharged by tree identity** with phase 2's graded candidate (`ce362596`'s tree `d3345d6d…` == the graded `7202e5e80`'s) | — | — |

**Standing cannot-answers, each a cannot-answer and never a failure:** `cargo-nextest` is not
installed, so the charter's *"full nextest run"* is discharged by `cargo test` and **the
substitution is stated in each sub-phase's commit message, never silently made**; **Tilt is not
running in this checkout and must not be installed**; `client/public/card-data.json` is **stale**
at this base, which produces a loud *unrelated* deserialization failure in two `phase-engine`
tests — expected, out of span, logged and not fixed, and **not regenerated**
(`gen-card-data.sh` rewrites three tracked catalogs and is an open user decision);
`cargo check --workspace --all-targets` **cannot run on this box at any commit**
(`crates/feed-scraper` takes default-featured `reqwest` → `native-tls` → `openssl-sys`, whose
build script fails for want of `libssl-dev`; `--exclude feed-scraper` is required, and the
failure is exit 101 with **zero** rustc diagnostics — a cannot-answer, never a build failure);
`crates/phase-server` is CI-verified only and no sub-phase's sweep reaches it. **And two
instrument facts of my own: `grep` here is ugrep 7.8.4, which reads nothing and exits 1 silently
if stdout is the file it reads — every pattern in this document is anchored; and a per-checkout
file (the rules text, and now the skill file) must be quoted with its checkout named, because
`cmp` says they differ** (§0.1).

---

## §15. THE ONE THING I WOULD WANT A REVIEWER TO ATTACK FIRST

**Both of revision 4's open questions are now CLOSED, and neither is re-asked.**

- *"Is there a third layer — neither a Rust production consumer nor a declared TS mirror — that
  consumes one of 3-i's three widened declared types, and that no instrument would red?"*
  **Answered YES by R2-G and measured twice: `protocol/` plus `client/src/network/protocol.ts`**,
  two hand-maintained committed registries, neither instrumented against a Rust type's shape
  change. Carried as §5.6's fourth closure term with §11 item 6's phase-4 obligation, and the
  rest of that sweep came back negative and is recorded as closure (§14.2).
- *"The prose layer: 21 occupancies attributed to no row, bounded rather than enumerated."*
  **Answered by R3-E, and revision 5 discharges it rather than restating it.** Round 3 reproduced
  the bound under two predicates (same 21, so the published lower bound is **tight** here), read
  all 21, and found **6 load-bearing**. Base rate 6 of 21 (29%), not the 2-of-5 revision 4
  feared, and **no occupancy adds a scope path.** All six are now named with their landing
  sub-phase: two in 3-i (`stack.rs:450-451`, `game_state.rs:21501-21502` — V-CENSUS-i's new
  spelling obligation) and four in 3-ii (`census:858`, `census:914`, `planner/mod.rs:3050`,
  `:3112` — the new **V-PROSE-ii** row). **I re-read all six myself**, so the attribution does
  not rest on borrowed measurement even though the 21-member sweep does.

**So revision 5's weakest link is a new one, and it is the decision I DECLINED to make:
D-FENCE-ADMIT (§5.1).**

Revision 4 decided D-SERDE-SHAPE at charter altitude, from the struct's own convention, and
round 3 **ruled that decision belongs in the charter**. **I did not decide D-FENCE-ADMIT.** A
reviewer should ask why the two cases are treated differently, and the honest answer is that
**I settled by reading everything about the fence that reading can settle, and the residue is a
judgement that reading cannot reach.** What reading settled, all of it this revision:

1. **The admission change is real and silent.** No serde attribute on the field; the custom
   `Deserialize` delegates and then normalizes **pins only**; `:2732` pins missing-`Option<T>` ⇒
   `None`; the surface is the **untrusted** decode arm; and **no test pins the old refusal**
   (asked as an absence). All five read.
2. **The struct cannot answer it.** **CMD-FENCE-OPT: 0 bare `Option` fields of 7**, with a paired
   positive. This is the measurement that distinguishes the two cases — `StackEntryDisplay`
   supplied a 6-of-6 convention and the fence supplies none, so the argument-from-existing-art
   that warranted D-SERDE-SHAPE **has no premise here.**
3. **The blast radius is bounded and the consequence is latent in 3-i.** `capture` sources from a
   total accessor in 3-i, so **no legitimately captured fence can hold `None` there** and a
   forged `None` matches no capture; the exploitable board first exists in **3-ii**. Derived by
   reading, and it is why this is a decision row rather than a rescope.
4. **The gate already has an owner.** §5.4 defers *"the replay and restore admission gates"* to
   phase 4, and round 13's phase-4 restore row is written for **exactly this payload shape** (*"a
   raw serialized payload with the controller key deleted … refused by the chokepoint's own
   refusal and not by the deserializer"*). So the enforcement is attributed, not orphaned.

**What reading cannot settle, stated plainly: whether a replay-authorization surface SHOULD keep
refusing a payload that omits an identity field.** That is a security-posture judgement about an
untrusted arm, and the three branches (α/β/γ) differ in what they cost elsewhere. **I state my
view — (γ) — and I attribute the decision to 3-i's plan with the obligation to argue it,
because a charter that recommends a posture change on an untrusted decode path without the
restore gate in front of it is recommending past its evidence.** That is the asymmetry, and it
is deliberate.

**The case against my own position, disclosed, because a reviewer should not have to find it:**
the parallel to D-SERDE-SHAPE is strong and cuts the other way. D-SERDE-SHAPE was admitted at
charter altitude precisely because the alternative branch *silently breaks a mirror nothing
instruments* — and D-FENCE-ADMIT's (α) branch *silently widens an admission nothing tests*,
which is the same shape of harm with a worse blast radius. On that reading I should have decided
it, and leaving it to 3-i risks (α)-by-omission, the exact outcome R3-A blocked on. **My answer,
and a reviewer may reject it: the difference is the premise, not the stakes.** Deciding
D-SERDE-SHAPE required reading a convention that exists; deciding D-FENCE-ADMIT would require
inventing one. **What I did instead of deciding is make omission impossible** — the decision is
a named row with three enumerated branches, a stated obligation that silence is a defect, a
verification row (**V-FENCE-ADMIT**) that asserts whichever branch is chosen, and a named probe.
**If a reviewer thinks that is one notch too weak and the charter should pick (γ), say so and I
will not defend the gap — it is the one place in this document where I chose attribution over
decision while holding a view.**

**The second-weakest, carried and unchanged, because round 3 ruled on it in my favour and the
ruling does not make it strong:** **D-SERDE-SHAPE** is a *protocol-visible* serialization choice
made at charter altitude on an argument from existing art, exactly as B-C's `""` was. Round 3
ruled it belongs here, on the ground that the alternative branch changes the **mirror's type**,
which is R1's cross-sub-phase subject. **The warrant is now stronger than revision 4's, because
R3-D's correction strengthened it**: the convention is 6 of 6 rather than a transcribed 5, and
it is keyed to CMD-OPT rather than to a list. I hold the recommendation more loosely than the
measurement under it, and the invitation to overturn it stands.

**The third, carried from revisions 3 and 4 because it is still true and still mine:** I moved
`client/src/components/stack/StackEntry.tsx` from 3-i to 3-ii on **my own judgement**, beyond
what B-A or B-B asked, because its only stated warrant in revision 2 is false in 3-i and the
edit is neither compiler-forced nor test-bearing there. **All three rounds re-derived the figures
that moved (3-i 10 → 9, 3-ii 5 → 8) and all three reproduced them, and §8 now checks seven
arrangements — none re-fires.** A reviewer who thinks the component belongs with the display
mirror should overturn **R1/R2 in §4.1**, not the figures — and R1 is labelled as my rule rather
than the charter's (R2-D), which makes it *easier* to overturn, deliberately.

**One borrowed fact I could not settle by reading and did not pretend to:** that the census's
write-key arm would actually red on an untagged new write site (§7.5, §14.2). I read the arm, its
defect function, its admissible-tag constant and its floor comment — **and the floor comment
states the growing direction is covered by the verdict, which is the strongest reading available
without a run.** I **paired it with the one probe this run already needs** (§14.2's census
target), so it costs no additional lock acquisition, rather than leaving it as a second
standalone unrun question. That is the most I can do from reading, and I say so rather than
promoting it.
---

## §16. DISPOSITION OF ROUND 2's SEVEN FINDINGS AND THREE MINORS — CARRIED, round 3 found every one disposed and none on a false ground

**Round 3's audit of this section, quoted because it is the strongest thing said about revision 4:**
*"All of R2-A–R2-G and all three minors are disposed of, and none is repaired on a false ground."*
Round 3 **executed** all three V-DEST commands, re-ran the §2.3 classifier verbatim, re-ran the
member-keyed reverse sweep, re-read the whole R2-E chain, re-measured the 80-record ledger and
re-verified every CR citation. **This map is carried; the only changes are where round 3's own
findings corrected a figure inside it, and each is marked.**

### The pattern, named as the orchestrator asked, and now named TWICE

**Round 2's class: a closure term or success criterion asserted in prose rather than enumerated
by a command that runs** — R2-A's *"4 census string constants"*, R2-B's *"the fence's consumers
are all in test files"*, R2-C's non-running awk. **Revision 4 applied §4.1's device uniformly
and fixed that class.** **Round 3's class is the same defect one level down: the hand-written
MEMBER LIST beside the command** — R3-B's 17, R3-D's five siblings, minor 3's six tokens.
**Revision 5's standard, and §14.1 audits the document against it: no enumeration without the
command that regenerates it.** The inventory: §2.2's occupancy-by-kind table reconciled to
**CMD-16**, §2.3's classifier (reproduced by round 3), §4.1's member-keyed reverse sweep and its
constructor table, §5.1's **CMD-OPT** and **CMD-FENCE-OPT** with their controls, §5.3's three
V-DEST commands, §5.6's four closure terms each with a command, §6.5's §(h) derivation rule,
§9/M2's and §9/F4's regenerating commands, §7.5's three write-key symbols, and §1.1's phase-4
classification read from round 13's own scope rule.

### Blocking

**R2-A — V-DEST's success criterion is unsatisfiable. REPAIRED by a DECISION, with the two cases
kept separate.** The criterion *"returns nothing"* is **withdrawn**. The decision is neither of
the brief's two routes alone but the one the measurement supports: **extend the edit set to the
claims, restate the criterion to exempt the plant, and separate the two by a stated principle
rather than a list** — *a key or a claim applied to the live codebase is 3-i's to edit; a
synthetic plant fixture is 3-i's to leave.* Fully set out at **§5.3/V-DEST**, with §2.2's
occupancy-by-kind table replacing the "4 census string constants" phrasing that hid the problem.
Three things beyond the finding: (a) **two more occupancies, in production**
(`game_state.rs:22026`/`:22043`); (b) **a precision correction** — removing the exempt entry does
**not** falsify census `:84`'s identity, because the bridge's body *is* `self.controller` so both
sides of the set equation shrink by one; the **roster and its companion count** go stale, a
narrower and specifiable edit (§13/4); (c) **a positive criterion for the plant**, so the tidy-up
deletion the old criterion would have rewarded now **reds**. **Round 3 executed all three
commands and confirmed the edit/leave principle sorts every occupancy it could find, and
confirmed the `:84` precision correction.** **CORRECTED BY R3-B:** the taxonomy's **total** was
17 and is **16** — see §2.2 and §17/R3-B. **T2 impact: none.**

### Material gaps

**R2-B — §5.6's closure term is measurably false. REPAIRED by replacing the term with a command
over the widened member.** `engine.rs:11883` is production, because `:11136`'s `#[cfg(test)]` is
a three-line `#[path]` module **declaration**, not a block. **And the term was the wrong
question**: `capture`'s signature does not change, so no `capture` caller is forced anywhere —
the decision-bearing question is who reads the **widened member**, which is exactly one line
(`game_state.rs:47676`, an inline test in a file already in scope, repaired to
`Some(PlayerId(0))`). The `capture` sweep found **24** sites against round 2's five, which makes
the finding's point twice over. Repaired at **§5.6 term 3**, with the measured instance carried
into §7.5 beside the F5 guard-2 fail-open it resembles. **Round 3 re-measured all of it and
confirmed T2 stays 9.**

**R2-C — M-D's auditability half is repaired by a command that does not run. REPAIRED by
executing a classifier and withdrawing a vacuous check.** `:194`'s `next_` is not awk's `next`
and `:195` is a literal `...'`. **§2.3 carries a classifier that ran**, with its class-1
predicate **stated in pattern form** — that predicate being the partition's one free parameter
and the reason all three earlier runs disagreed. **And the finding goes further than round 2 took
it: "partitions to 231 exactly" is VACUOUS** — any total classifier over 231 lines sums to 231,
so round 2's reproduction of the total was guaranteed before it ran. The check is withdrawn and
replaced by the one that carries information: the single assert-class member lacking an explicit
`Some(` comparand, regenerated by command and **invariant under three differing predicates.**
R2-C(iii) adopted in full — **the object partitioned is grep LINES, not sites**, with
`phase-3-planner-inputs:282`'s *"a LOWER BOUND, not a population"* extended to all nine cells.
**ROUND 3 RE-RAN THE CLASSIFIER AND REPRODUCED ALL NINE CELLS AND THE TOTAL**, and agreed the
vacuity argument is correct — the first cell-level reproduction in this run.

**R2-D — R1 is an authored rule presented as a derivation. REPAIRED by re-labelling, keeping the
rule and every figure.** Round 13 `:2954` is verbatim-correct, `:2956-2957` immediately says the
grouping clause has no subject in this charter, and this project's own rendering shows
*"translation mirror"* **denotes a locale mirror**. R1's derivation from the grouping clause is
**withdrawn**; R1 stands as **the planner's rule**, re-warranted on coherence. **R2's green-tree
derivation is sound and kept as a derivation. R1's outcome is right and no figure moves.** §1
records the consequence round 2 did not draw: counting `types.ts` as its own path is not the
"conservative direction" but **the only reading the clause supports.** Round 3 verified every
ground and agreed *"the re-labelling and the strengthened §1 reading stand on round 13 alone."*
**CORRECTED IN PROVENANCE BY R3-C, in revision 4's favour:** the supporting SKILL.md quotation
was verbatim at the cited line **of the main checkout's copy**, round 3 measured the worktree's,
and **both copies support the locale reading anyway** — so the conclusion is untouched and the
repair is to name the copy (§0.1, §1, §17/R3-C).

**R2-E — V-ABSENT-SPELL's assertion is narrower than the constraint. REPAIRED by replacing the
fixture pair with a PROPERTY, provable with no build.** The chain is round 2's measurement and
it was re-measured in full (`information_fingerprint` → `fingerprint_of` →
`last_pass_information` → `standing_pass_available`, ending `last_fp == &current_fp`); its
precision correction is adopted — **the fingerprint is the memo's value, compared for equality,
not the map key.** The repair: `PlayerId` is `pub u8`, so both destinations' present arm renders
through `u8::to_string()`, **whose image is exactly the ASCII-digit strings `"0"`–`"255"`.**
**Round 3 re-read the whole chain and confirmed the property is sound.** **CORRECTED BY ROUND 3's
MINOR 2:** revision 4 stated the property as the `must`-requirement *"contains at least one
non-ASCII-digit character"*, which is **sufficient but not necessary** and forbids `""` — the
very spelling B-C warrants at the sibling destination. **Restated in §5.1 as the property itself**
(*not an element of `u8::to_string()`'s image*), with the non-digit character as its cheap
witness; `""` satisfies it by emptiness. Carried into V-ABSENT-SPELL in both §5.3 and §6.3.

**R2-F — §3 drops the six failures M-B's repair depends on. REPAIRED.** §3 carries
**`passed=28779 failed=6 ignored=19` with the `2 known card-data + 4 census arms` split, at the
point of use**, and the same form appears at every other point of use (§5.3's interim-verification
paragraph, §10/M-B, §14's borrowed list). The verified-vs-testimony split of Entry 238 §A is
preserved rather than flattened, and *"do not re-probe it"* is kept. **Round 3 confirmed the
figure appears in that form at all four points and that the split is preserved rather than
flattened.**

**R2-G — §15's third-layer question answers YES, and the layer is `protocol/`. ADOPTED as the
closure's fourth term, with two corrections that widen the gap.** `protocol/baseline.json` plus
the `protocol/changes/` directory (**80 records**) is a hand-maintained, committed
protocol-surface ledger, and `checkProtocolHistory` (`scripts/protocol-versions.mjs:84`) is an
**append-only integrity check** over the ledger's own historical blobs — it reads nothing from
Rust source and **cannot red on a Rust type's shape change.** §2.1's root cause holds a fortiori.
**Correctly NOT a 3-i scope miss** — §5.4 defers every protocol surface to phase 4, and
`#[serde(transparent)] PlayerId` plus D-SERDE-SHAPE's absent-key branch mean no wire byte moves
in 3-i. **Two corrections, both measured:**

1. **The record is mis-identified.** Entry 241 §B verified that
   `protocol/changes/e1e92950-5822-48cf-a67a-6e63448cdd68.json` *"contains `StackEntryDisplay`
   with surfaces `full`, `lobby`, `wire`"* — which is true — and the review and the brief both
   then call it *"the record that declared `controller`'s addition to `StackEntryDisplay`."*
   **It is not.** Its `reason` reads: *"GameState gains display-only **printing** on GameObject
   (printing/base_printing), LKISnapshot, **StackEntryDisplay**, LibrarySearchCardView,
   EmblemSource and the debug library row DebugLibraryCardView (CR 203.1/206.1)"*. Its subject is
   the **printing sidecar.** The existence + surfaces were verified; the *member* was inferred.
2. **No record in the JSON ledger declares `controller` on `StackEntryDisplay` at all** —
   `grep -l "StackEntryDisplay" protocol/changes/*.json` returns **exactly one** file (the
   printing record); the two records containing the token `controller` use it as an ordinary word
   (*"a controller-chosen defender"*, *"controller-arranged placement"*) and name no `StackEntry*`
   type; and `baseline.json` contains **no** `StackEntry*` token. **The declaration that does
   exist is in the OTHER hand-maintained registry**: `client/src/network/protocol.ts:520`, under
   protocol-version entry **48**. Round 2 swept `protocol.ts:520` and classified it *"doc comments
   only"*, treating it as a negative; it is a doc comment **and** it is the ledger entry for this
   member.

**So the gap is wider than round 2 stated, in the direction that matters for phase 4**, and
**round 3 independently re-measured every element of both corrections and confirmed the
orchestrator's own Entry 241 §B paragraph is false.** Carried as §5.6's fourth closure term,
§5.4's deferral, and **§11 item 6** — and §11 item 7 now adds the T2 consequence §0.1 exposed.

### Round 2's three minors — each repaired, none re-findable

1. **§5.3's ~20-row disjunction. Repaired: §5.3's final row names one landing phase per row id**,
   split explicitly into the 3-ii list and the 3-iii list. **Round 3 confirmed.** Revision 5 adds
   **V-PROSE-ii** to the 3-ii list and **V-FENCE-ADMIT** as a 3-i row.
2. **§5.3's V-RC mechanism.** `cr733_resolved_stack_push.rs:244-250` is
   `matches!(…, Err(ResolvedStackPushReplayInvariantError::UnknownController(p)) if p == PlayerId(99))`
   — a **pattern binding**, so the payload widening makes `p: Option<PlayerId>` and
   `p == PlayerId(99)` a **compile error** requiring `p == Some(PlayerId(99))`, not a changed
   report string. **Round 3 verified the pattern binding verbatim and confirmed the same mechanism
   recurs at `game_state.rs:47676`.** **Revision 5 adds what BOTH rounds missed and round 3's own
   minor 1 caught: the report string changes TOO**, because `#[error("… unknown controller
   {0:?}")]` renders the payload (§5.1, §17/minor 1). The mechanism was corrected; the
   *rendering* was then undeclared.
3. **§4.1's mirror-layer closure command was keyed on the Rust type name.** **Repaired: the
   stronger member-keyed reverse sweep is the published command**, with its indentation failure
   mode and its control stated beside it. **Round 3 ran it: exactly 10 declarations, matching
   member-for-member.**

### Two findings of revision 4's own, carried

**N1 — two production rustdoc occupancies of the bridge's name, and six name-free prose
references, named by no row in any prior revision or review.** `game_state.rs:22026` and
`:22043` are cross-references inside the **instrument reader's** rustdoc; `:22026` states its own
ground as a *mutual* cross-reference that 3-i unilaterally breaks and leaves `(above)` false in
production for a whole sub-phase, and `:22043` cites a measurement the deletion carries away.
Both are adjudicated in §5.3/V-DEST on §9/M9's device, and both are sequenced against 3-ii's
deletion of the whole rustdoc (§9/M6). **No T2 impact.** **This finding was the seed of §15's
weakest link in revision 4, and R3-E is its harvest: the same device was owed in four more
places, now carried as V-PROSE-ii.**

**N2 — D-SERDE-SHAPE: a decision 3-i owes, with a mirror-breaking failure mode, settled from the
struct's own convention.** `StackEntryDisplay.controller` carries bare `#[serde(default)]` while
its Option-bearing siblings carry `#[serde(default, skip_serializing_if = …)]`. Carried forward
unchanged onto an `Option`, the bare spelling serializes `None` as `null`, which the mirror
`controller?: PlayerId` — `PlayerId | undefined` under `"strict": true` — **cannot hold, and
nothing instruments a mirror.** That is B-A's defect class inside 3-i, on the one mirror
revision 3 keeps there. The conforming spelling makes `None` an **absent key**, which the
existing mirror already expresses correctly. Settled by reading: the `null`-emission fact is
pinned by this repository's own test prose (`deterministic_game_state_serde.rs:2725`).
**Subsumes B4**, and **round 3 ruled both that the subsumption is genuine and that the decision
belongs at charter altitude.** **CORRECTED BY R3-D:** *"all five"* sibling `Option` fields was
wrong at one member in each direction; the Option-**bearing** set is **six, 6 of 6 conforming**,
and it is keyed to **CMD-OPT** rather than to a list (§5.1, §17/R3-D). **The universal holds and
strengthens.** T2 unchanged at 9 under both branches.

---

## §17. DISPOSITION OF ROUND 3's SIX FINDINGS AND FOUR MINORS — NOTHING SILENT

**One of the six is DECLINED AS STATED and repaired on a different ground (R3-C); the other five
and all four minors are repaired, each with the place named.** Round 3's audit of rounds 1 and 2
is carried at §10 and §16; round 3 found both maps complete.

### Blocking

**R3-A — 3-i's Goal states a closure that is measurably false, and the absence-shape decision is
owed by three widened types and made for one. SUSTAINED AND REPAIRED, in four places, and the
repair goes past the reviewer's stated minimum.** Orchestrator-verified on its measured core, and
I re-measured every element myself (§14.2). The repair:

1. **The Goal is re-scoped** (§5.1): the serialize side is stated and provable; the decode side
   is stated with its one exception named; *"No behaviour changes"* is replaced by a statement
   scoped to the boards this sub-phase can construct. **The reviewer blocked on the closure
   sentence rather than the decision's altitude, because §16's headline claim is that every
   closure term is a command or an enumeration and this one was neither. That framing is
   accepted, and the sentence is now scoped and attributed rather than absolute.**
2. **The fence gets its own decision row, D-FENCE-ADMIT** (§5.1), naming its absence shape, its
   decode-admission consequence, three enumerated branches (α/β/γ), and the obligation that 3-i's
   plan choose and argue — *"silence is a defect, and (α) chosen by omission is the defect R3-A
   names."*
3. **`UnknownController` crosses no serde boundary, and this is now measured rather than
   absent** (§5.1): the enum derives `Debug, Clone, PartialEq, Eq, thiserror::Error` and nothing
   else, and the type is absent from `client/` and `engine-wasm` entirely.
4. **A new verification row, V-FENCE-ADMIT** (§5.3), with the two existing refusal legs asserted
   unchanged and a paired positive; plus **V-RT3 extended** in 3-ii (§6.3) and the **enforcing
   gate handed to phase 4** explicitly (§5.4, §6.4, §11 item 5).

**Three things revision 5 adds beyond the minimum repair, all derived by reading:**
(a) **the fence's custom `Deserialize` normalizes PINS ONLY** (`:21417-21425`, read), so nothing
other than serde's required-field error was ever refusing a missing `controller` — which is what
makes the loosening total rather than partial; (b) **no test pinned the old refusal** (asked as
an absence), so the change is silent and V-FENCE-ADMIT is the first pin on it; (c) **the
behavioural consequence is LATENT in 3-i and first reachable in 3-ii**, because `capture` sources
from a total accessor in 3-i so no legitimate capture holds `None` — which is why this is a
decision row rather than a rescope, and why **no figure moves**. **T2 impact: none** —
`game_state.rs` is path #1 of nine, `derived_views.rs` #2, and §8's sensitivity table now carries
the (γ) branch explicitly. **Why the charter does not DECIDE it: CMD-FENCE-OPT returns 0 of 7, so
the struct supplies no convention — the full argument, with the case against it, is §15.**

### Material gaps

**R3-B — "the bridge's 17 occurrences" is 16. REPAIRED by replacing the figure with a command,
and by stating the instrument lesson as a rule.** Orchestrator-verified; **I re-ran it myself:
`git grep -o … | wc -l` → 16**, per file `derived_views 1 / scenario 1 / stack 1 / game_state 6 /
census 4 / manabrew 1 / game_decision 1 / render-game 1`. The 17 was
`7 callers + game_state×6 + census×4`, which **double-counts `game_state.rs:21505`** — at once
one of the seven production callers and one of `game_state.rs`'s six. **Revision 4's own §14
kind-enumeration already summed to 16**, so the document contradicted itself and the prose half
was wrong. Repaired at **§2.2** as **CMD-16** with its per-file breakdown, with the kind table's
total reconciled to it, and with the 12-vs-16 reconciliation stated at §5.6 term 1 so the two
figures can never again look like a disagreement. **The six name-free prose references do not
contain the name and are counted nowhere.** Nothing downstream moves — the kind table, the
edit/leave principle and all three V-DEST commands are correct. **The rule, stated in §2.2 and
§9/M8: ask for a total directly; an assembled figure can double-count a member of two classes.**
Recorded in §13/8 that the 17 was carried by the orchestrator too, because the transferable part
is the instrument and not the blame.

**R3-C — DECLINED AS STATED, repaired on a different and sharper ground. The central charge —
*"an inserted word inside a sentence presented as verbatim"* — is WRONG, and relaying it as
stated would introduce the error it alleges.** Measured by me in **both** copies (§0.1, with
`cmp`):

- **MAIN checkout** `.claude/skills/engine-implementer/SKILL.md`: the T2 clause is at **line 56**
  — **exactly the coordinate revision 4 cited** — and it **does** read *"its **six** mirrors add
  nothing"* (`git grep -c "its six mirrors add nothing"` → 1). It carries **no**
  protocol-version exclusion.
- **WORKTREE** copy at `ce362596`: the same sentence is at **line 176**, reads *"its mirrors add
  nothing"* with no "six", and **does** exclude protocol-version surfaces.
- `cmp`: **differ, byte 102, line 3.**

**So revision 4 quoted a real sentence verbatim, at the correct line, of the copy loaded as this
project's live skill, and round 3 measured the other copy.** There is no fabrication and no wrong
coordinate. **What is genuinely wrong, and it is this run's own standing lesson one file over
(`cr-rules-copies-differ-per-worktree`, `regrep-the-version-in-force`): neither document named
the copy.** Repaired in three places:

1. **§0.1** records the skew as an instrument error of the run's — including that the
   orchestrator's own Entry 241 §B is its origin, having quoted main's copy with no file and no
   line — and **makes it a documentation rule: a quotation from a per-checkout file names the
   checkout as well as the line.** Applied throughout, and added to §9/M8.
2. **§1** keeps the citation, names both copies with both renderings, and records that **the
   locale reading survives in both**, so the point the citation made is untouched — and that the
   conclusion rests on **round 13 `:2956-2957` alone**, which I verified verbatim. **The SKILL.md
   citation was never load-bearing**, which both round 3 and the orchestrator agree.
3. **§1.1 carries the clause the skew hid, which is the half of R3-C that SURVIVES and is the most
   valuable thing in the finding:** the worktree's copy excludes **protocol-version surfaces**
   from T2 outright and main's carries no such clause, so quoting the grouping half alone omitted
   something real. **That exclusion is a NEW phase-4 input no governing document carries**, and
   §1.1 settles its consequence by reading rather than deferring it: **phase 4's T2 is 8 under
   round 13 (which governs) and 3 under the worktree's copy; T1 = 4; the conjunction fails under
   both, with the margin widening from 5 to 10.** **No phase-3 figure moves**, enumerated at
   §1.1(b). Phase 4's obligation is to state which authority it counted under (§11 item 7).

**The selective-quotation half is therefore sustained and acted on; the fabrication half is
declined with its measurement.** Recorded at §13/7 as this run's fourth true-finding /
wrong-prescription instance.

**R3-D — D-SERDE-SHAPE's five-sibling enumeration is wrong at one member in each direction.
REPAIRED by replacing the list with CMD-OPT.** Orchestrator-verified exactly; **I re-ran it
myself.** The list **omitted** `token_image_ref: Option<TokenImageRef>` (`:97`, attribute at
`:96`), a genuine `Option` field, and **included** `printing`, which is
`DisplayOnly<Option<SharedPrinting>>` (`:102`) and not an `Option` field. **So the genuine
`Option` siblings are five but not those five, and the Option-bearing set is six.** Repaired at
**§5.1** with **CMD-OPT** plus a six-row table giving each member's declaration, attribute and
line, and **two controls** keyed to commands for the *"only bare `#[serde(default)]`"* claim.
**The universal HOLDS AND STRENGTHENS — 6 of 6 conforming, `controller` the only bare
`#[serde(default)]`, `source_name` and `kind_label` carrying no attribute at all — so the
recommendation gets stronger, not weaker**, and **V-SERDE-SHAPE now asserts the convention by
command rather than by transcription** (§5.3). §16/N2 is corrected. **Round 3's altitude ruling
is accepted and recorded: D-SERDE-SHAPE belongs in the charter, and B4 is genuinely subsumed.
What does not belong at charter altitude is the asymmetry — and that is R3-A, now repaired.**

**R3-E — the account §15 asked for, supplied: the bound is tight at 21, and 6 of the 21 need an
edit no row names. REPAIRED by naming all six, each with its landing sub-phase and its device.**
Round 3 reproduced revision 4's 21-member bound exactly, re-ran it under §2.3's code-half
predicate (which also catches trailing comments) and got **the same 21** — so **the published
lower bound is tight here**, which is itself an answer §15 wanted. It read all 21 and found **six
load-bearing and attributed to no row**. **I re-read all six myself** (§14.2), and they are now:

| occupancy | why it is load-bearing | lands | device |
|---|---|---|---|
| `stack.rs:450-451` | term-3 tag whose arrow target is `→ ResolvedStackPushReplayInvariantError::UnknownController(PlayerId)` — a **type spelling 3-i's own widening falsifies**, three lines above a forced edit in a listed path | **3-i** | **V-CENSUS-i's new spelling obligation** (§5.3) |
| `game_state.rs:21501-21502` | same shape: `→ StackResolutionEntryFence.controller: PlayerId`, one line above the forced `capture` edit | **3-i** | same |
| `census:858` | narrates phase 1's routing of three sites *through* `controller_for_unwidened_instrument()`; the referent is retired | **3-ii** | **V-PROSE-ii** (§6.3) |
| `census:914` | same, in the ROUTED-IN-PHASE-1 block beside the declared fixtures | **3-ii** | V-PROSE-ii |
| `planner/mod.rs:3050` | *"THE ONE DIVERGENCE FROM PRODUCTION'S TEXT … through `StackEntry::controller_for_unwidened_instrument()`"* — **the replica test's own statement of what makes it an instrument.** The load-bearing one of the four | **3-ii** | V-PROSE-ii, **sequenced with V-TR1/2/3 and §9/M6** |
| `planner/mod.rs:3112` | *"this line now reads `entry.controller_for_unwidened_instrument()`"*, inside the repair protocol that itself names *"the next certain arrival is PHASE 3's WIDENING"* | **3-ii** | V-PROSE-ii |

**Why the two groups split as they do, which makes this a class rather than six special cases:**
each claim lands in **the sub-phase that removes its referent** — exactly M10's rule for the two
`EXEMPT_DEFINING_MODULE` entries and exactly V-DEST's for census `:84`'s roster. The first two
are falsified by **3-i's** widening of a destination type; the last four by **3-ii's** retirement
of the instrument reader. **§9/M2 is extended** to cover the arrow-target type spelling, which
the census's three-token check is blind to; **§9/M9 is extended** to the four retirement claims;
**§12 records that none of the six reclassifies a site**, so no out-of-bounds act is created.
**Base rate 6 of 21 (29%), not the 2-of-5 §15 feared, and no occupancy adds a scope path** — all
six are in files §5.2 and §6.2 already list or in the test-excluded census (§8's enumeration).
**The 15 inert members and their reasons are accepted as round 3's measurement, labelled**
(§14.2); nothing here turns on them beyond their non-attribution.

**R3-F — a census arm reds on 3-iii's own named V-WA edit, and the seam notes do not say so.
REPAIRED by one obligation, with its three symbols read.** §7.2 gives 3-iii *"`game_state.rs` —
V-WA's inline leg on `replace_controller`"*, and that leg creates a new **write-key member**:
`WRITER_NEEDLE` is `".replace_controller("` (census `:1020`) and the four walked roots include
`crates/engine/src` with inline `#[cfg(test)]` modules **in**.
`every_writer_key_member_goes_through_the_authority` (`:3795`) walks every write-key member and
takes its verdict from `writer_member_defect` (`:3778`), which reds `NoClassification` for an
untagged member and `NotTheAdmissibleClassification` for a tag lacking
`WRITER_KEY_ADMISSIBLE_TAG` — **which I read by symbol: `"CTRL write kind-warranted-write"`
(`:3750`)**, a constant no prior revision quoted. The population assertion is a **floor**
(`:3831-3840`), so growing is fine — **and the floor's own comment says exactly why, in
capitals**: *"the loop above already visits EVERY member and reds any new one that is untagged or
mistagged, so the GROWING direction is covered by the verdict itself."* **Repaired at §7.5** as
a stated obligation (*V-WA's new inline site must carry the single admissible
`CTRL write kind-warranted-write` classification*), with **V-CENSUS-iii asserting it** (§7.3) and
the parallel to F5 guard 2 and `engine.rs:11136` named. **Adds no scope path** — it is an
obligation on a site `game_state.rs` already carries. **Labelling, because round 3 labelled it
the same way: I read the arm, its defect function, its admissible-tag constant and its floor
comment; I did not run it** (§14.2), and §15 records that I paired the settling run with the one
probe this run already needs rather than leaving a second standalone unrun question.

### Round 3's four minors — each repaired, none re-findable

1. **`UnknownController`'s rendered form is undeclared. REPAIRED at §5.1 and §5.3/V-RC.**
   `resolved_commands.rs:1403-1404` is `#[error("stack-push command references an unknown
   controller {0:?}")]`, read verbatim, so widening the payload changes the diagnostic's **text**
   (`PlayerId(99)` → `Some(PlayerId(99))` / `None`). **The minor also finds a real defect in
   revision 4's taxonomy**: §5.1 split the seven into *"three with a declared type"* and *"four
   needing a rendered-absence decision"* as though disjoint, and **this member is BOTH** — §5.1
   now says so and adds it as a fifth destination-side decision. **The decision needs no
   invention**: the derived `{0:?}` render satisfies the site's own *"must SHOW absence"* tag
   (`stack.rs:449-454`) on both arms, so 3-i **adopts it and states that it did**. V-RC pins the
   rendered form on both arms; §16's minor-2 entry records that the *mechanism* was corrected in
   revision 4 while the *rendering* stayed undeclared.
2. **D-ABSENT-PROPERTY's predicate is sufficient, not necessary. REPAIRED at §5.1 by restating
   the property itself.** *"Must contain at least one character that is not an ASCII digit"*
   forbids `""`, which **is** non-colliding with `u8::to_string()`'s image and **is exactly the
   spelling the sibling destination uses under B-C** — so revision 4's two decisions were in
   tension and nothing said so. Restated as **"not an element of `u8::to_string()`'s image,
   witnessed for any non-empty candidate by a non-ASCII-digit character"**; `""` satisfies it by
   emptiness. Soundness re-verified (`PlayerId(pub u8)`; both sites render `.0` inside a
   `format!`). Carried into V-C5, V-ABSENT-SPELL (§5.3, §6.3) and §5.5's existence proof, where
   `""` is the spelling the `match` arm uses.
3. **§4.1's six-token disposition is wrong at two of six. REPAIRED at §4.1 by a constructor
   table keyed to a command.** Measured by me: `StackDisplay.test.tsx:125` (opened `:124`) and
   `VisualPackStackCommand.test.tsx:295` (opened `:291`) are **`buildGameObject`**
   constructions, not `buildStackEntry`; the other four (`StackDisplay.test.tsx:120`, `:395`,
   `VisualPackStackCommand.test.tsx:107`, `:169`) are `buildStackEntry`. **The conclusion
   STRENGTHENS**: `GameObject.controller` is not widened by phase 3 at all, so the two
   `buildGameObject` tokens cannot be forced by any sub-phase, and the four `StackEntry` tokens
   remain unforced because `0` stays assignable under both widenings. Both files remain test
   files, excluded from T2. **Same class as R3-D, and §14.1 lists both as the enumerations now
   keyed to commands.**
4. **Two coordinate notes. BOTH REPAIRED.** (a) `damageCause.ts` is at
   **`client/src/animation/damageCause.ts`** (`git ls-files`, read), **not** under `cardVfx/`
   where §6.2's neighbouring citations sit; revision 4 cited it as a bare basename beside
   `cardVfx/` siblings. **Every client path in this revision is written from `client/` down**
   (§4.1, §6.2), and `cardFlightSpecs.ts`'s own `cardVfx/` path is confirmed. (b) The document's
   one glob, `protocol/changes/*.json`, is not in a scope-path section — but §11 item 6 makes it
   a **phase-4 obligation**, so charter mode wants the **directory form `protocol/changes/`**
   when it becomes a scope entry. **Repaired at §5.4 and §11 item 6**: the directory form is the
   scope-entry form, and the glob survives only inside the quoted `grep` command, where it is an
   argument rather than a scope path.

---

**END OF CHARTER REVISION 5.** Phases 1 and 2 are untouched and remain ACCEPTED. The three-way
split stands, confirmed by all three reviewers, none of whom would re-cut it. **T2 = 9 / 8 / 5–7
with margins 4 / 5 / 6, T2 binding in all three, and the conjunction FAILS in all three
sub-phases under every stated T1 reading. Phase 4 fails at T2 = 8 under round 13 and at 3 under
the worktree's skill copy (§1.1). No recursion and no second-level firing.** The worktree
`/home/rajah/git/phase/.claude/worktrees/onstack-3a` is at
`ce36259618e94c4dd6854ae3c524b073585140cd` and clean, the main checkout is clean, I ran no
compiling cargo command, claimed no cargo lock, and edited no source file.

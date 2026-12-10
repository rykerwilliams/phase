# PHASE PLAN — `onstack-3a-ii` phase **3-i**, "Represent absence at every destination" — **REVISION 4**

`/engine-planner`, **phase-plan mode**. Output is one phase plan. I wrote none of revisions 0, 1 or
2, and I am defending none of them. I did not review this plan, did not implement it, did not
commit, and did not claim the cargo lock. Read-only discovery; **zero compiling cargo commands**;
one probe **requested** of the orchestrator and still queued (§5.2).

**Loop state:** round 1 returned NOT CLEAN (2 blocking, 3 material, 2 low); round 2 NOT CLEAN
(1 blocking, 5 material, 6 low); **round 3 NOT CLEAN — 2 material, ZERO blocking.** The blocking
trend is **2 → 1 → 0**. **This is round 4 of a 4-round budget — the last round.** Round 3's two
items are disposed in **§0.6**, which is the section a round-4 reviewer should read first; round 2's
twelve remain disposed in **§0.5**, and round 3 re-measured every one of those repairs and found
them all holding.

**This is a NARROW revision, not a restart.** Round 3 found **no blocking defect**, confirmed the
gate a fourth time independently (**T2 = 9 < 13; the conjunction FAILS at every T1 — 1, 2, 4 or 7;
margin 4; no decomposition**), and re-ran every load-bearing measurement in revision 2 — all held.
**Both of its findings sit inside §6.2 (Sizing): its charter basis and its criteria application.
Neither changes a prescribed edit, a test, a scope figure, or the gate verdict, and this revision
changes none of those.** What it changes is enumerated in §0.6 and nowhere else.

---

## §0. IDENTITY AND PROVENANCE

Every count below is **either** re-derived from the named command **or** labelled as borrowed at
its point of use, per §10's table (L3 NARROWED IN REVISION 4, §0.7). **That is the standing rule of
this revision**, adopted because the orchestrator's own count family has now been wrong three times
in this loop (a comment counted as a call site; a near-miss on `GameObject.controller` tokens; the
round-1 review's line count).

**PROVENANCE LABELLING, stated once because the loop has already paid for an unlabelled
reproduction.** Revision 3 is a **narrow** revision of revision 2 (§0.6). Every claim, measurement,
trace and prescription carried from revision 2 keeps **revision 2's** label — the phrase
*"new in revision 2"* throughout this document means exactly that, and was relabelled from
revision 2's own *"this revision"* so no reader can mistake revision 2's additions for mine.
**Revision 3's own additions are enumerated in §0.6 and labelled `NEW IN REVISION 3` at each point
of use** (they are: §0.2's section map, §6.2's M1 and M2 repairs, §4.3.3's ledger fold-in, §9's and
§10's corrected rows, §10 items 6-7 and 10, and §10's round-3 re-run split). **Nothing else moved.**
This matters here more than it would elsewhere: **M1 exists because revision 0 reproduced a frozen-
charter paragraph near-verbatim WITHOUT quotation marks, and two further revisions then treated the
charter's own clause as the plan's prose.** An unlabelled reproduction is the defect this loop is
still paying for in round 4.

| thing | measured by me, with the command | prior statement | verdict |
|---|---|---|---|
| charter file | `phase-charter-revision-5` | — | — |
| charter lines / md5 | **2550** (`wc -l`) / `46397b7bfe1fc5a2c9e1b49449aebe89` (`md5sum`) | same | ✅ |
| paired verdict file | `phase-charter-revision-5-review-round-4` exists | round 4 CLEAN | ✅ |
| **revision 2 (under revision)** | `phase-3i-plan-revision-2`, **2693** lines, md5 `afeee072ceb15403129aeefa117175fd` | same | ✅ |
| **round 3 review** | `phase-3i-plan-review-round-3`, **104** lines, sha256 `ecfb99c1344764699f899ba5d1ae619f7d2c362eae1c57ffd9e8f2ffad1f8102` | same | ✅ |
| revision 1 (superseded) | `phase-3i-plan-revision-1`, **2122** lines, md5 `cb03c0372cbeed20c292db3817ff36f8` | same | ✅ |
| **round 2 review** | `phase-3i-plan-review-round-2`, **156** lines, sha256 `3ac072b125ee30ef784dc12795de281fdb20bd20a3c66b45091bd04205b2e99c` | same | ✅ |
| round 1 review | `phase-3i-plan-review-round-1`, **99** lines, sha256 `3c93f4a29e4a524574a3ad096ac9328be319421dc7d06e0b15b35be7e280ed69` | brief once said 100 | ⚠ **99** — see note |
| revision 0 (superseded) | `phase-3i-plan`, **1548** lines, md5 `ee9aa1f1a0921297d140637f37a098df` | same | ✅ |
| parent charter | `phase-charter-round-13`, **3111** lines, md5 `c675ebc4864513e4d1f2665c06765981` | same | ✅ |
| worktree HEAD | `ce36259618e94c4dd6854ae3c524b073585140cd` | `PHASE_3i_BASE` | ✅ |
| worktree tree | `d3345d6d70c0b8bd40ab3fc0d6d2e721cb0ca013` | same | ✅ |
| porcelain | **0 lines** on entry and **0** on exit | must stay clean | ✅ |
| rules copy md5 | `89cb0227aa6a4e0b2510e3b4c4e45cb2` | same | ✅ |

**The round-1 review is 99 lines, confirmed a third time** (`wc -l`). Revision 1 reported this,
round 2 independently confirmed it against `tail -c1` = `0a`, and the revision-2 brief now carries
the correction. Recorded rather than silently normalised, because identity in this run is taken on
**line count + md5 + the paired `-review-N` file**, so a figure I could not reproduce is reported.

Identity on every governing document was taken on **line count + md5 + the paired verdict file**,
never the filename and never the header. I did **not** open `phase-charter-FROZEN` (the decoy, md5
`3f38769f9c68ada8471fd88e44ebb2b2`, 1519 lines); rounds 9–13 all open `# Phase Charter (round 8)`.
I did **not** open the four charter review rounds or the phase-1 / phase-2 plan review rounds.

**Every code coordinate below was read by me in `/home/rajah/git/phase/.claude/worktrees/onstack-3a`
at `ce362596`** — not the main checkout. Every CR number was re-verified in **that worktree's**
rules copy as **rule number + quoted sentence, never a line coordinate**.

### 0.1 Precedence, and the authorization set — stated with its command

**PRECEDENCE IS NOT "LAST WINS":** `phase-charter-round-13` → `phase-charter-revision-1-round-3`
(on direct disagreement with round 13) → `phase-charter-errata` **E1–E8** (on every clause they
name). `phase-charter-revision-1` and `-round-2` are **SUPERSEDED** and are cited nowhere.
`phase-3-planner-inputs:14-18` states the errata set as E1–E7 and is **stale on E8**; I used
`phase-charter-errata` itself.

**The errata that carry USER authority are E6, E7 and E8 — three, not two, and not E1.** Stated
with the command rather than carried, for the reason `§(zz.3)` demands derivation rules over
figures:

```sh
grep -n 'Authorized by the user' .git/engine-implementer-runs/onstack-3a-ii/phase-charter-errata
#   275:**Authorized by the user on 2026-11-10**   (E6, header :273)
#   347:**Authorized by the user on 2026-11-10.**  (E7, header :345)
#   430:**Authorized by the user on 2026-11-16.**  (E8, header :428)
```

**E1 is NOT one**, and I read its own header rather than inferring: `:16-17` is *"**Raised by:**
phase 1, review round 12 (MED). **Status:** correction below is authoritative; the charter text is
unchanged"* — authoritative on the run's own authority, with no user involved. The asymmetry is why
this is worth a paragraph: **a user authorization cannot be reversed on an agent's own read; an
adopted review finding can be re-examined on measurement.** Mislabelling E1 would inflate an agent
decision to user authority; omitting E7 deflates a real user decision to agent level.

**Nothing in this plan works around, edits or requires reversing E6, E7 or E8.** E7 is *applied*
(§4.5, §7 step 8). E1's substance is complied with (§6.11: ASCII hyphen in every prescription).

### 0.2 THE CHARTER SECTION MAP — and the citation rule this loop paid for twice

**A bare `:NNNN` into a 2550-line MULTI-PHASE charter is not a citation unless it names its phase
section.** This loop has produced that exact failure twice — once the orchestrator's, once
revision 2's (M1, §0.6) — so this revision treats the check as **mechanical**: before accepting
what any charter line is said to govern, resolve it against the map, re-derived here by me with its
command.

```sh
grep -n '^## ' .git/engine-implementer-runs/onstack-3a-ii/phase-charter-revision-5
#   722:## §5. PHASE 3-i    …  so §5 = 722-1266   <-- MY phase
#  1267:## §6. PHASE 3-ii   …     §6 = 1267-1387
#  1388:## §7. PHASE 3-iii  …     §7 = 1388-1501
#  1502:## §8. RECURSIVE PHASE-FIT CHECK  …  §8 = 1502-
```

| charter line | section | phase it governs | what it says |
|---|---|---|---|
| **`:1252`** | **§5** | **3-i — mine** | *"T1 = 1 under the charter's unit definition, **2** under the strictest alternative reading."* |
| **`:1259-1261`** | **§5** | **3-i — mine** | *"**D-FENCE-ADMIT adds no unit**: it is the same mechanic's third destination declaring absence, and it is the decision the other two already carry."* |
| `:1263` | §5 | 3-i | *"Conjunction: FAILS under both readings — T2 = 9 < 13."* |
| **`:1489`** | **§7** | **3-iii — NOT mine** | *"T1 = 1 under the charter's unit definition, **up to 7** under the strictest possible reading"* |
| `:1491-1493` | §7 | 3-iii | the round-13 *"vocabulary is that mechanic's API surface"* quotation |

**Every charter citation in this plan now carries its section**, and the two `:1489` / `:1259-1261`
rows are the subject of M1's repair in §0.6 and §6.2.

**Per-checkout quotation rule, applied throughout:** every quotation from a per-checkout file (the
rules text; `.claude/skills/engine-implementer/SKILL.md`, which **differs between checkouts** —
35759 B on main vs 50907 B in the worktree) **names the checkout as well as the line.** I needed
the skill file for no figure here: T2's authority for this run is round 13, which carries neither
the "six" nor the protocol-version exclusion, and none of 3-i's nine paths is a version constant,
script or pin.

---

## §0.5. DISPOSITION OF ROUND 2'S TWELVE ITEMS

Every item is disposed explicitly. **Nothing is silently repaired, and no disposition moves a defect
elsewhere in the document.** Eleven repaired; **one** (L12's count) **declined on measurement**, with
its caveat carried as round 2 required.

| # | finding | disposition |
|---|---|---|
| **B1** (blocking) | §6.2's U1 warrant is **type-scoped** while U1's contents include two decisions that are **not types** (D-ABSENT-VOCAB's three constants + four rendered destinations; D-SERDE-SHAPE). Plus: V-C1 is one row asserting **two units'** serialize surfaces | **REPAIRED by the second of the two routes the brief offers: the non-type decisions become their own units. T1 = 2 → T1 = 4.** U1's warrant stays **exactly** type-scoped (round 2 found it sound there, and I do not widen a warrant whose narrowness is the finding). **U2 = D-SERDE-SHAPE**, **U3 = D-FENCE-ADMIT**, **U4 = D-ABSENT-VOCAB** — each qualifying on **all five** of revision 1's own U2 criteria, which I re-applied to each candidate one at a time. **V-C1 is SPLIT into V-C1-DISP (U2) and V-C1-FENCE (U3)**, which removes the one-surface-two-units smear; the row count goes 14 → **15** and that is a **split, not a new assertion**. A stated attribution rule now makes row→unit a function. **⚠ The charter warrant revision 2 gave for T1 = 4 was FALSE and is replaced in revision 3 (M1, §0.6): the band it cited is PHASE 3-iii's (`:1489`, §7), 3-i's own band is `1 or 2` (`:1252`, §5), and T1 = 4 therefore EXCEEDS 3-i's chartered band — it is a DEPARTURE, disclosed as one in §6.2, §9 and §10, on the clause-falsification warrant.** **T2 = 9 unchanged, margin 4, T1 ∧ T2 still FAILS at any T1 — which is why no count or warrant in this row moves the gate.** §6.2, §6.10 |
| **MG2** | V-FENCE-ADMIT leg (a) loses the borrowed test's **discriminating power** (`controller` is not a unique field name); and §7 step 3.11 never names the fixture **VEHICLE** | **REPAIRED, both halves, and the measurement is sharper than round 2's.** (a) Re-derived by me: `crates/engine/src/types/` declares **33** `pub controller: PlayerId,` fields and **zero** of them carry a serde attribute on the preceding line, so **all 33 are required and all yield the identical `missing field \`controller\`` text** — 32 of them are not the fence's. (Round 2 enumerated 16 without claiming a total; the total is 33.) So the token assertion is **demoted to a cheap secondary check, explicitly labelled non-discriminating on its own**, and the discriminating power is moved to a **differential**: the same payload decodes with the key present and fails with only that key removed. That is **the borrowed test's actual discipline**, which revision 1 summarised away — at `game_state.rs:46607-46611` the removal is **navigated** into `["waiting_for"]["data"]["resume"]["ManaAbility"]` on a fixture (`answered_zero`) that decodes. (b) **Two vehicles are now named, each doing what the other cannot**, and the production vehicle's fixture art is **in this very file**: `game_state.rs:49770-49779` already builds a `GameState` whose `stack_resolution_session = Some(StackResolutionSession { entries: vec![StackResolutionEntryFence::capture(&entry)], … })`, and `:23779-23781`'s field carries `#[serde(default, skip_serializing_if = "Option::is_none")]` with **no rename**, so the JSON path is `["stack_resolution_session"]["entries"][0]`. §6.10 V-FENCE-ADMIT, §7 step 3.11 |
| **MG3** | A6 is **dischargeable by reading**; the art is two files away | **REPAIRED — A6 becomes MEASURED, re-measured by me rather than borrowed.** `crates/engine/src/types/format.rs`: derive at **`:592`**, `#[serde(remote = "Self")]` at **`:593`**, `pub struct FormatConfig` at **`:594`**, and **`:609`** `#[serde(default, deserialize_with = "deserialize_range_of_influence")] pub range_of_influence: Option<Box<RangeOfInfluenceConfig>>` — **a field-level `deserialize_with` under that exact container attribute**, with the helper at `:555` and the architecture rustdoc from `:676`. **The caveat is carried, because neither instance suffices alone:** `:609` carries `default` alongside, so it proves the attribute **composes and is honoured** under `remote`, **not** the missing-field branch; the missing-field branch is pinned separately on `chosen_tappers`. **The two together discharge A6.** And the costed fallback ladder — the 7-field wire shadow struct with `Option<Option<PlayerId>>` and its field-drift hazard — is **DROPPED** as dead weight. §4.1 ground 3, §7 step 3.2, §10 |
| **MG4** | the A1 contingency claims **charter authority** at a destination the charter's sentence does not name, and the quotation widens silently between its two uses | **REPAIRED, and the question the plan skipped is now asked and answered on measurement.** I read charter `:1175` in place: the fallback sentence sits **immediately after** the existence proof *"`Some(p) => encode_player_id(p)` and `None => String::new()`"* — `encode_player_id` is **manabrew's**, so *"this destination's `""`"* is scoped to the manabrew destination. Round 2's reading verifies. The scenario fallback is now stated as an **EXTENSION of charter `:1175` with its own argument**, never *"chartered verbatim"*, and **both** points of use (§5.2 and §10's A1 row) now quote the sentence with `""` intact and label the extension as mine. **F5's reach, measured:** `grep -n 'F5' phase-charter-round-13` returns **nothing** — F5 is a charter-revision-lineage finding, not round 13's — and charter rev 5 `:1601` settles F5 **into 3-ii (mechanism) and 3-iii (further rows)**, over the census **push-authority roster** family (`PUSH_AUTHORITY_NEEDLES`, `CONTROLLERLESS_PUSH_AUTHORITIES`, `CONTROLLERLESS_FIXTURE_AUTHORITIES`, `push_occupancy_is_undeclared`). **So F5 licenses an additive declaration IN THE CENSUS, not a declaration at `scenario.rs`** — and the extension's argument is written out in §5.2 accordingly |
| **MG5** | §7 step 9 has **no clippy leg** | **REPAIRED — the leg is added as leg 5**, `cargo clippy -p phase-engine -p phase-llm -p manabrew-compat --all-targets -- -D warnings` under the same `flock` + isolated target dir, with `--workspace` forbidden (`feed-scraper` → `openssl-sys`). All three package names re-verified by me (`crates/engine/Cargo.toml:2` = `phase-engine`; `crates/phase-llm/Cargo.toml` `name = "phase-llm"`; `crates/manabrew-compat/Cargo.toml` `name = "manabrew-compat"`). The lint classes a rewrite of this size introduces are named as **what the leg would catch, explicitly NOT as measured predictions** — round 2 itself recorded that whether a class fires is build-settled and that the gap stands either way. §7 step 9 |
| **MG6** | the prescribed CR 400.7 annotation is a **verified citation put to an unlicensed USE** | **REPAIRED by splitting the annotation, which is what round 2 required.** I verified 400.7 verbatim in this worktree's copy — *"An object that moves from one zone to another becomes a new object with no memory of, or relation to, its previous existence."* — and read the fence's own rustdoc at `:21340-21343`, which uses it for **entry-locality**: *"It reads only data stored on the entry; in particular it never rebinds a departed source through the live object map (CR 400.7 / CR 113.7a)."* **400.7 now annotates entry-locality only**; the **admission** is annotated to the derived whole-struct `PartialEq` + V-RT3, which is where §6.11 already put it correctly. CLAUDE.md's *"Do not annotate boilerplate, serialization, or plumbing"* bears directly and is cited at the prescription. §6.11, §7 step 3.2 |
| **L7** | the borrowed round-1 sweep holds **in substance** and is **FALSE AS WORDED** | **REPAIRED by rewording, and I re-read the counterexample rather than carrying it.** `client/src/components/stack/StackEntry.tsx:64` declares `details?: StackEntryDisplay` and **`:210`** is `const liveController = details?.controller ?? entry.controller;` — a production reader of `StackEntryDisplay.controller` outside the nine paths. It is **unforced** (mirror type unchanged, `None` unreachable at 3-i) and `StackEntry.tsx` is chartered to **3-ii**; its own comment at `:205-209` calls the `??` *"this file's own established structural fallback for a prop the sole production caller always supplies … not a semantic choice between two engine fields."* **Every use of the lockstep concession now reads "no FORCED reader outside the nine paths."** T2 = 9 stands. §6.2, §10 |
| **L8** | *"both legs dischargeable as written"* overstates, and plants a **vacuous pass one phase ahead** | **REPAIRED — the handoff note is reworded and now says what 3-ii must write instead.** Under (γ) V-RT3 leg (b)'s *named* comparison cannot execute at all, because the forgery is refused at decode; 3-ii discharges it by **substituting a refusal assertion for a comparison**. (γ) remains the only branch that does not *falsify* leg (b), so the lead ground is untouched. §6.10 handoff paragraph |
| **L9** | a **container**-level `#[serde(default)]` is the one silent revert nothing forbids | **REPAIRED — executable constraint (a) is extended to forbid it, and I re-measured the attribute set.** The fence's only container attribute is `#[serde(remote = "Self")]` (`:21349`, derive at `:21348`); of its **7** fields only `target_pins` (`:21359`) and `legacy_selected_target_incarnations` (`:21364`) carry field attributes; `controller` (`:21353`) carries none. A container `default` routes every missing field to `Default::default()` — `None` for `Option<PlayerId>` — **silently restoring (α) with the attribute still in place.** Free constraint, dangerous direction, and this file's fence region is also edited by 3-ii and 3-iii. §7 step 3.2 |
| **L10** | MG4-of-round-1's repair pins the **constant's** value, not production's **use** of it | **REPAIRED by restating the row's reach accurately; the prescription is NOT re-executed.** Round 1's prescription achieves less than round 1 claimed and revision 1 executed it faithfully — that is round 2's own finding and I adopt it. The row now says: the 3-i assertion pins **the production constant's value**, and **not** that any render still consumes it; the two engine constants are `pub`, so no dead-code diagnostic fires if a render stops consuming them, and the consumption assertion is `DEFERRED(phase 3-ii)`. (`ABSENT_CONTROLLER_ID` is file-private, so an unused-const warning **does** catch it there — and the new clippy leg is what runs that warning.) §6.10 V-ABSENT-SPELL |
| **L11** | no expected-count reach guard on the census **ARMS** | **REPAIRED, with the number re-derived rather than carried.** `grep -c '#\[test\]' crates/engine/tests/integration/stack_entry_controller_classification_census.rs` → **14**. Step 8.7 now carries *"expect **14** arms to execute and 14 to pass"* as the arm-level reach guard beside step 9 leg 1's suite-level guard. Same family as this run's `ok. 0 passed; 2780 filtered out` vacuous pass. §7 step 8.7, §7 step 9 |
| **L12** | **FOUR** is right, the orchestrator's **THREE** was wrong; keep four, carry the independence caveat | **DECLINED ON MEASUREMENT as to the count — four is kept — and the caveat is carried in full, which is what round 2 asked for.** This is the one item not repaired by a change of substance, and declining is legitimate here precisely because round 2 verified the restatement against the bodies and agreed the count. **The caveat, stated at the point of use:** §4.3.3 itself says the two constraints *"now share one derivation"*, so **four counts distinct PROPOSITIONS while the INDEPENDENCE of their support is weaker than "four" implies** — constraints 1 and 3-restated both descend from `chained_tail_within`'s `let mut depth = 1i32`. §4.3.3 |

**Carried forward unchanged, per the brief's settled list and round 2's own verifications:**
route (i) and **its lead ground** (the four-branch truth table, audited row by row); the counting rule
(reading X); the frozen charter, the three-way split, the seam's borrowed GREEN probe
(`28779 / 6 / 19`, **not re-probed**) and R1/R2 keeping `StackEntry.tsx` in 3-ii; **T2 = 9, margin 4,
T1 ∧ T2 FAILS**; **Note 1's arithmetic at 11**; **§8 = the charter's 12 bullets, nothing added**
(round 2 re-ran it item by item); all three of revision 0's uncharted findings; **CR 109.4 correctly
dropped**, with round 2's independent read of all seven lettered sub-rules confirming each **assigns**
a controller to something off the stack; and revision 1's repairs of round 1's MG3/MG4/MG5/N6/N7,
each of which round 2 verified.

**One settled item is STRENGTHENED rather than carried, on round 2's measurement** (§4.1's
case-against, third bullet): revision 1 conceded *"nothing refuses it until phase 4."* Round 2
measured that as the **conservative** direction — the fence's only consumer is
`matches_captured_entry` and **all three production call sites are fail-closed on mismatch**
(`engine.rs:1117-1130` → `Err(ActionNotAllowed)`; `engine.rs:11048-11052` → `None` via
`fenced_prefix.next()?`; `engine_resolve_batch.rs:665-666` → `false` from an `.all(..)`). Since
`capture` is total at 3-i, an admitted `null` fence can only **DENY** a resolution session, never
**forge** a match. **Labelled BORROWED from round 2 at its point of use** (§4.1, §10) — I did not
re-run those three call sites.

---

## §0.6. DISPOSITION OF ROUND 3'S TWO ITEMS AND ITS ONE NOTE

Round 3 returned **NOT CLEAN — 2 material, 0 blocking**, and stated that **neither finding changes a
prescribed edit, a test, a scope figure, or the gate verdict**. It re-ran every load-bearing
measurement in revision 2 and **all of them held** (33/0 with a positive control round 3 added
itself, the recovered MG2 differential, the production-vehicle art and wire path, A6's promotion with
its caveat at all three points of use, MG5's package names and `--all-targets`, MG6's whole
annotation surface, L7–L11, L12's decline, the 15-row tally, the no-tenth-path and mirror-free
sweeps, the probe spec's "unchanged in substance"). **This revision therefore repairs two paragraphs
of charter fidelity and one table's internal consistency, and changes nothing else.**

| # | finding | disposition |
|---|---|---|
| **M1** (material) | The T1 = 4 warrant is a **cross-phase citation**: the band quoted is phase **3-iii's**; 3-i's own chartered band is never stated; and a frozen-charter clause in 3-i's own section that is **directly opposed to U3** is neither quoted nor disclosed, and is misattributed to revision 0 at `:1380`. Five sites, two of them the worst possible: §9's *"charter's position"* column and §10's *"what is MINE rather than the charter's"* item 6 | **REPAIRED IN FULL, on the honest warrant, which is STRONGER than the invented one.** All three of round 3's facts re-derived by me from scratch (§0.2's map; the three charter lines read in place; `grep` over revision 2 for every citation site). **(a)** 3-i's own band is now **stated** — charter **`:1252`, inside §5** — and T1 = 4 is stated **plainly to EXCEED it**. **(b)** Charter **`:1259-1261`, inside §5**, is now **quoted as the charter's**, the departure from it is **disclosed as a departure**, and `:1380`'s *"revision 0's"* misattribution is corrected: revision 0 reproduced the charter's paragraph near-verbatim without quotation marks, which is how three successive revisions came to treat a frozen-charter clause as the plan's own prose. **(c)** The **warrant is replaced, not patched** — and its MECHANISM is corrected again in revision 4 (M3, §0.7), because revision 3's version was chronologically impossible: `:1252`'s band is **inherited byte-identically from `phase-charter-revision-4:907`** and was authored when `FENCE-ADMIT` occurred **0** times anywhere in the charter lineage, so `:1259-1261` is **not** its premise but **revision 5's ground for carrying it forward unchanged over a newly added, independently branchable decision row**; rounds 1 and 2 **falsified that clause by measurement** (§4.1 ground 4's direction asymmetry; the not-a-type criterion) — **so the band is not re-derivable over revision 5's own decision set**, which licenses T1 > 2 without needing any charter sentence to say so. **(d)** The false claim is **removed at all five sites**: §0.5's B1 row, §6.2, §9 `:2493`, §10's MEASURED item 5, §10 item 6. §0.2, §6.2, §9, §10 |
| **M2** (material) | Criterion 3 (*"its own production entry point"*) is applied under **two incompatible readings in one table** — U2 satisfies it **with** `derive_views`, U4's cell makes **distinctness from** `derive_views` the satisfying fact — so *"each of the three non-U1 units qualifies on **all five** criteria"* is false under the distinct reading; and the **unit anchor is quoted at `:1416-1418` and then never used as the test** | **REPAIRED, with the count KEPT at 4 and the reasons for keeping it stated and disclosed.** Round 3 judged **T1 = 3** the better reading but **deliberately did not file the count**, because 4 sits inside round 2's own derived 3–4 range. **Three repairs, all in §6.2. (a) Criterion 3 is now applied under ONE reading — the weak one (*"the production entry point its own discriminating test enters through"*) — and is explicitly recorded as NON-DISCRIMINATING BY CONSTRUCTION**: it is a *recording* requirement the Verification Matrix needs, not a separator. U4's *"none of which is `derive_views`"* parenthetical is **relocated to criterion 2**, where non-uniformity across U1's destinations is licensed. **(b) The "all five" claim is now true as stated** under that single reading, and the criterion that carries the **discriminating** weight is named: **criterion 2**, the one round 3 scrutinised and declined to fault. **(c) The anchor is used as the test, and its operative clause is recorded as having no subject**: §2 measures that **no skill checklist fires on 3-i**, so *"implementable by a single skill-checklist pass"* has nothing to range over here; the **residual** clause is applied, and the direction of its force is stated — it is an **anti-inflation floor** (layer-spread must not multiply units), **not a merge ceiling** (co-location in one file's edit legs is not mechanic identity). **The case against — round 3's T1 = 3, which §7 step 2's interleaving supports — is written out in §6.2 rather than left for the reviewer to supply**, together with the three reasons I keep 4 and the measured fact that **the gate is insensitive to the choice**. §6.2 |

**The one note round 3 offered rather than filed — FOLDED IN.** L12's independence caveat named
three measurements and placed constraints 1, 3 and 5 but **not constraint 2**, whose own support
(the **live** `.unwrap_or_default()` at `manabrew-compat/src/lib.rs:3603-3605`) is measured in the
body two paragraphs above it. The ledger now names **four** measurements and places **all four**
propositions, and the fold-in **strengthens** the caveat's own point rather than diluting it: the
fragility is **confined to constraints 1 and 3**, which share the depth-1 derivation, while
constraints 2 and 5 rest on separate measurements. The joint-failure consequence (*"two of the four
fall together"*) and the fallback count (three) are unchanged. §4.3.3

**What this revision does NOT change, stated so a round-4 reviewer can skip it:** no prescribed edit
in §7; no row in §6.10 and no row attribution; **T1 = 4, T2 = 9, margin 4, conjunction FAILS**; the
probe spec in §5.2 (vocabulary, hoist shape and both destinations identical — round 3 diffed it
against revision 1 and found only framing differs); §8's twelve bullets; Note 1 = 11; every §0.5
disposition. **Every MEASURED / BORROWED / UNMEASURED status in §10 is carried exactly as revision 2
set it — A1, A2, A4 and A7 stay unmeasured, A3 and A5 stay measured, A6 stays promoted with its
caveat: no assumption is promoted or demoted in this revision.** The only additions to §10 are the
**new measurements this revision itself made** (the section map and the three charter lines) and the
record of **which of round 3's measurements I re-ran**.

---

## §0.7. REVISION 4: WHAT CHANGED

**Revision 4 is revision 3 plus the mechanical corrections in this table, and NOTHING else.**
**T1 = 4, T2 = 9, margin 4, the FAILS verdict, every prescribed edit, every scope path, every
Verification Matrix row, the 15-row tally, every test and every CR citation are unchanged in
substance.** No section is reopened and no new argument is added. Per §0's convention, every claim
carried from revisions 2 and 3 keeps **its own** revision's label; only the items below are
revision 4's, and each is marked `IN REVISION 4` at its point of use.

| # | round-4 item | revision-3 coordinate | what changed |
|---|---|---|---|
| 1 | **M3** (material) | §6.2 `:1548-1551`, `:1559`, `:1564-1565` | **The warrant's MECHANISM, which was chronologically impossible.** Revision 3 said the charter *"computed `1 or 2` on the stated premise that D-FENCE-ADMIT adds no unit."* Two commands settle it: `:1252` is **byte-identical** to `phase-charter-revision-4:907` (each line `md5sum`s to `b34286b1c23c123ef7790e88e062e339`), and `grep -c 'FENCE-ADMIT'` returns **0** over revision 4, round 13, `phase-charter-revision-1-round-3` and the errata against **37** over revision 5 — so the band sentence was authored before its subject existed anywhere in the lineage. **Replacement:** `:1259-1261` is revision 5's **appended ground for carrying the inherited band forward** over a newly added, independently branchable decision row; falsifying it leaves the band **not re-derivable over revision 5's own decision set**, so `:1252` does not foreclose **T1 > 2**. It does **not** license T1 = 4 — that rests on the criteria plus the anchor, and revision 3's separation of the two is kept. **Round 1's B2 and round 2's B1 are unchanged and still carried:** only the mechanism connecting the clause to the band changed |
| 2 | **M3**, hand-off site | §0.6 / M1 disposition `:196` | same mechanism substituted; *"licenses T1 > 2"* preserved verbatim |
| 3 | **M3**, hand-off site | §9 `:2764` | same mechanism substituted, in the row whose facing column is headed *"charter's position"* |
| 4 | **M3**, hand-off site | §10 item 6 `:3004-3006` | same mechanism substituted, in the item headed *"what is MINE rather than the charter's"* |
| 5 | **M3**, residual labels | §0.5 / B1 `:148`; §6.2 `:1481` | *"premise-falsification"* → *"clause-falsification"*. Two label-only hits a wider sweep than the four measured sites found; no reasoning added |
| 6 | **M2** (material) | §10 `:2959` | the census row now **names its population and its author**: 31 / 31 / 39 is **revision 2's**, borrowed from **revision 2**, **not round 3's** (round 3's review contains no census); revision 3's own figure is **41 / 40 / 49**. Consistent with item 7 — it underwrites no surviving integer |
| 7 | **L1** (low) | §6.2 `:1660` | *"~20 … across nine sections"* **reformulated, not refreshed**: the clause names its command and carries no integer and no unmeasured section count. (The other `~20`, at `:2011`, is unrelated — deferred row ids — and is untouched.) |
| 8 | **L2** (low) | §6.2 `:1578` | **orphan heading DELETED** — it had no body. `:1668`'s list is now the only unit list and its heading is kept exactly as it was; `grep -c '^#### Unit list'` = **1**, and no cross-reference anywhere in the plan pointed at the deleted heading |
| 9 | **L3** (low) | §0 `:26-27` | the standing rule **narrowed to what is true**: every count is re-derived from its named command **or** labelled as borrowed at its point of use, per §10's table. The rule is kept, not deleted |
| 10 | **L6** (low, HARD FLAG) | §6.2 `:1663` | the T1 = 3 move's **PRECONDITION** is now stated adjacent to the word *"mechanical"*: folding D-SERDE-SHAPE, a non-type decision, back into U1 reinstates exactly the subject of round 2's **blocking** finding B1, so U1's warrant must be widened first. The arithmetic (**9 + 2 + 4 = 15**, the V-C1 split survives, row→unit stays a function) is restated nowhere and re-derived nowhere |
| 11 | identity only | `:1` | title relabelled **REVISION 4**. No other revision-3 self-label, loop-state sentence or provenance label is touched |

**NOT REPAIRED — carried as executor notes.** Round 4's remaining two items change no edit, row,
test, scope path or gate verdict, and are recorded here as dispositions only, not re-argued:

- **M1 (round 4) — NOT REPAIRED, carried as an executor note.** §6.2's anchor-provenance argument
  rests on an absence claim (`grep -n 'checklist pass'` → no hit) measured over **one of three**
  charters, and it is false of both that outrank revision 5: round 13 `:2951` restates the clause,
  and `phase-charter-revision-1-round-3:823` restates **and applies** it in the **merge** direction
  on a count. The plan's conclusion — attribute the anchor to the skill, cite it with its checkout —
  is unaffected; the premise was measured over too narrow a document set.
- **L4 (round 4) — NOT REPAIRED, carried as an executor note.** The keep-4 reductio at `:1636-1640`
  rebuts *"co-location ⇒ identity,"* which round 3 did not assert, and so does not engage round 3's
  actual test (separability into a pass of its own).

**Round 4's verdict, recorded once:** 3 material / 0 blocking / 5 low (its L5 withdrawn into its
M3), with the reviewer's own statement that the plan is **implementable exactly as written**. The
4-round plan-review budget is exhausted; revision 4 is a correction pass, not a fifth round.

---

## §1. STEP 0 — PREMISE VERIFICATION (hard gate)

3-i references **no card**, so Scryfall is not the authority. The gate is discharged against the
artefact the premise rests on: **the code coordinates the charter attributes to this sub-phase**,
each re-measured rather than inherited.

### 1.1 The four carried notes — all four re-measured, carried from revision 1

**Note 3 — CONFIRMED, and the defect is WIDER than the note states.** At `game_state.rs`: `:21501`
is `source_id: entry.source_id,`; the tag runs **`:21502-21504`**; the `PlayerId` token is on
**`:21503`**; the site is `:21505`. The charter's `:21501-21502` window, cited at six places,
**does not contain its own subject.** The decision beside it — that the arrow-target *type
spelling* is a governed obligation the census's three-token check is blind to — is **right**.

**And FOUR term-3 tags carry an arrow-target type spelling 3-i falsifies, not two.** All ten tags
read individually; round 1 reproduced all four positives and **both** negative controls.

| tag, keyed by content | arrow target | 3-i falsifies it? |
|---|---|---|
| `derived_views.rs:2801` — the display projection's field-init tag | `→ StackEntryDisplay.controller: PlayerId` | **YES** — path #2 |
| `derived_views.rs:2806` — the same projection's `None`-arm tag | `→ StackEntryDisplay.controller: PlayerId` | **YES** — same type |
| `stack.rs:450-451` | `→ ResolvedStackPushReplayInvariantError::UnknownController(PlayerId)` | **YES** (charter names it) |
| `game_state.rs:21502-21504` | `→ StackResolutionEntryFence.controller: PlayerId` | **YES** (charter names it) |
| `render/game.rs:157` | `` → `seat_label(PlayerId, viewer)` `` | **no** — signature does not widen |
| `manabrew-compat/src/lib.rs:3593` | `` → StackObjectDto.controller_id via `encode_player_id(PlayerId)` `` | **no** — `encode_player_id(id: PlayerId) -> String` (`:3062`) does not widen |
| `scenario.rs:4580` | `→ a scenario-render description string` | **no** — names no type |
| `game_decision.rs:176` | `→ an LLM decision FINGERPRINT prompt string` | **no** — names no type |
| `game_state.rs:59613` | `→ the term-3 bridge's own return` | **referent deleted** (name-free) |
| `game_state.rs:59638` | `→ the term-3 bridge` | **referent deleted** (name-free) |

The two extra members are in `derived_views.rs`, **path #2 of nine — no scope path is added**, and
both are resolved by *deletion* rather than rewrite (§7 step 2). The two non-falsified spellings
are the **control** that makes this a measurement and not a sweep artifact.

**Note 4 — CONFIRMED, keyed by variant name.** At `resolved_commands.rs`: `#[error("stack-push
command references an unknown controller {0:?}")]` at **`:1400`**, `UnknownController(PlayerId)` at
**`:1401`**, **`:1402-1403` a different variant** (`TriggerFiringShapeMismatch`). The charter's
`:1403-1404` (at `:779`/`:2501`) is wrong; its `:1401` (at `:636`/`:751`) is right. Derive list at
**`:1394`**: `Debug, Clone, PartialEq, Eq, thiserror::Error` — **no `Serialize`, no `Deserialize`**.

**Note 1 — settled at 11, and used at 11 throughout.** `git grep -n "seat_label" --
crates/phase-llm/src/render/game.rs` → **14** occurrences = **1 declaration (`:86`) + 1 comment
(`:157`, the term-3 tag, which transcribes the signature) + 12 call sites**, so *"the other"* is
**11**. The charter said 13, the orchestrator said 12, revision 0 derived 11, round 1 confirmed 11.
The universal holds: of the 11 other call sites the comparands are `state.active_player`,
`state.priority_player`, `player.id` ×3, `trigger.controller`, `AttackTarget::Player(player)`,
`object.owner`, `PlayerId(controller)`, `PlayerId(1)`, `PlayerId(0)` — **none is an `Option`.** The
signature does not widen; the absent spelling is chosen at the call site.

**Note 2 is 3-ii's** (the `controlled_by_other_seat` gate; `15` is an *assembled* figure). Not
adopted; it appears in no claim of mine.

### 1.2 Every charter figure I depend on, re-derived at `ce362596`

| figure | command | result |
|---|---|---|
| the bridge's occurrence total | **CMD-16** | **16**, per-file `derived_views 1 / scenario 1 / stack 1 / game_state 6 / census 4 / manabrew 1 / game_decision 1 / render/game 1` |
| the fence has no `Option` convention | **CMD-FENCE-OPT** | **0** `Option` fields of **7** total, paired positive 7 |
| `StackEntryDisplay`'s populations (N6) | **CMD-OPT**, all three counts | **6** `Option`-**bearing**; **5** plain `Option<T>`; bare `#[serde(default)]` count **1**, on `controller` |
| the fence's only widened-member read | `git grep -nE "(fence\|captured\|fences\|entry_fence\|resolution_entry)\.controller\b" -- crates client` | **exactly one line**, `game_state.rs:47676` |
| term-3 tag population | `git grep -c "CTRL read 3 "` over the four walked roots | **10 tags / 7 files**; the 7 are a subset of the nine |
| no test pins the fence's required-`controller` refusal | `git grep -n 'remove("controller")' -- crates/engine` → **exit 1**; `git grep -n '\["controller"\]'` → 2 hits, both `zones.rs` | confirmed, **with the paired positive the charter asserted without one**: `git grep -c 'remove("target_pins")' -- crates/engine` → **4 hits in 2 files** |
| the `UnknownController` variant population | `git grep -n "UnknownController" -- crates client` | **4**; **no new variant anywhere** |
| the fence/error types are mirror-free | `git grep -n "StackResolutionEntryFence\|ResolvedStackPushReplayInvariantError\|UnknownController" -- client crates/engine-wasm` | **exit 1** — load-bearing for §4.1 ground 4 |
| **NEW (MG2): the `controller` field population** | `grep -rn --include=*.rs '^\s*pub controller: PlayerId,$' crates/engine/src/types/ \| wc -l`, then the same with `-B1 \| grep -c '#\[serde'` | **33** declarations, **0** carrying a serde attribute above → **all 33 required, all yielding identical `missing field \`controller\`` text**; **32 are not the fence's** |
| **NEW (L11): the census's arm count** | `grep -c '#\[test\]' crates/engine/tests/integration/stack_entry_controller_classification_census.rs` | **14** |
| **NEW (MG3): `deserialize_with` under `remote = "Self"`** | `grep -n 'remote = "Self"\|deserialize_with = "deserialize_range_of_influence"\|pub struct FormatConfig' crates/engine/src/types/format.rs` | `:593` / `:609` / `:594`; helper at `:555`, architecture rustdoc from `:676` |

### 1.3 Two charter test-list entries, re-measured

- **`fantastic_four_bounded_loop.rs` names NO 3-i subject.** Zero hits for
  `StackEntryDisplay|StackResolutionEntryFence|by_default_controller|controller_for_unwidened|UnknownController|stack_entry_details`
  (exit 1), against a **paired positive of 13** for the identical pattern on
  `spell_controller_is_derived.rs`. Its 18–22 raw `controller` tokens are `objects[&x].controller`
  and `TypedFilter::default().controller(..)` — **a broad grep is a different instrument from a
  narrow one and cannot refute it.** A harmless over-inclusion in charter `:1033`; test files are
  excluded from T2 outright, so **no figure moves.**
- **`owner_printing_carriers.rs` constructs a `StackEntryDisplay` and is NOT forced.** Zero
  `controller` tokens (exit 1). `stack_row_with` (`:195`) clones a derived row and mutates only
  `printing`. Measured negative, recorded so the next sweep does not re-discover it.

---

## §2. STEP 1 — APPLICABLE SKILLS, WITH LATER-PHASE STEPS CARRIED AS `DEFERRED`

| skill | fires on 3-i? | disposition |
|---|---|---|
| `/add-engine-variant` | **NO** | **The parameterization filter has no subject.** 3-i widens an existing variant's *payload* (`UnknownController(PlayerId)` → `(Option<PlayerId>)`) and three field types; it adds no sibling to any enum. `git grep -n "UnknownController"` → 4 occurrences, none a new variant. Charter §5.5 states this and it reproduces. The sibling-cluster smell likewise has no subject |
| `/oracle-parser` | **NO** | no file under a parser root changes; **Nom Compliance is N/A**, stated in §6.6 rather than omitted |
| `/add-engine-effect`, `/add-keyword`, `/add-trigger`, `/add-static-ability`, `/add-replacement-effect`, `/add-interactive-effect`, `/casting-stack-conditions`, `/add-ai-feature-policy`, `/add-card-data-pipeline` | **NO** | no effect, keyword, trigger, static ability, replacement effect, player choice, casting/stack-flow change, AI feature, or card-export shape change |
| `/add-frontend-component` | **NO** | 3-i edits **one TS rustdoc** (`types.ts:2309-2311`). No component, no `GameAction`, no `WaitingFor`. `StackEntry.tsx` is **3-ii's** by R2 — **and L7's reader at `:210` is in that file, so it is 3-ii's too** |
| `/card-test` | **NO** | no cast-pipeline runtime test; 3-i covers zero cards by construction (§6.1) |
| `/validate-cr-annotations` | **YES** | every CR number in §6.11 was grep-verified as **number + quoted sentence** in **this worktree's** copy (md5 `89cb0227…`) before being written — and **MG6 is the third distinction in that family**: a verified-rule-*exists* check is not a verified-*citation* check, and a verified citation is not a verified **USE** |

**Checklist steps belonging to later phases, carried rather than omitted** (phase-plan mode's rule):

- `/add-engine-variant`'s full checklist, incl. `cargo engine-inventory` → **`DEFERRED(phase 4)`**,
  where `resolved_commands.rs` gains a *new* replay-invariant error variant.
  `data/engine-inventory.json` is gitignored and its contents at this base are a stated
  **cannot-answer**.
- `/add-frontend-component`'s component and fixture steps → **`DEFERRED(phase 3-ii)`**
  (`StackEntry.tsx:210`/`:212`/`:215-218`, `cardFlightSpecs.ts:101`,
  `client/src/components/stack/__tests__/`).
- `/casting-stack-conditions`' restore/replay admission steps → **`DEFERRED(phase 4)`**
  (D-FENCE-ADMIT's **enforcing** gate; §4.1 narrows its question rather than creating it).
- §(a)/MED-3's four-branch decision (the instrument reader's fate) → **`DEFERRED(phase 3-ii)`**.
  **3-i does not touch `controller_for_unwidened_instrument`**, and its rustdoc's own
  `DEFERRED(phase 3)` becoming `phase 3-ii` is an edit **3-ii** owns, sequenced against V-DEST.
- §(h)/CR 608.2h at `last_known_permanent_controller` → **`DEFERRED(phase 3-ii)`**. Named because
  §(h) is the measured hole in §(f)'s compile-error backstop: measured, **both sides are already
  `Option<PlayerId>`, so 3-i gets no type error there and changes nothing there.**

---

## §3. STEP 2 — ANALOGOUS TRACE (hard gate)

Four analogues, each traced end to end with its full path. **The fourth settles D-FENCE-ADMIT**
(§4.1), and **a fifth, smaller trace is new in revision 2 and settles A6** (§3.5).

### 3.1 Traced feature #1 — `announcement_window_controller`'s phase-1 extraction and `Option` return

3-i's own mechanic, already performed once on the authority side; 3-i performs it on the
destination side.

```
crates/engine/src/types/game_state.rs:21896-21898
    pub fn by_default_controller(&self) -> Option<PlayerId> { Some(self.controller) }
        — already Option-returning and TOTAL
  → crates/engine/src/game/derived_views.rs:2853-2866
    fn announcement_window_controller(state, entry) -> Option<PlayerId>
        body    :2865  .map_or_else(|| entry.by_default_controller(), |obj| Some(obj.controller))
        rustdoc :2851-2852  "`None` is UNREACHABLE in this phase and becomes reachable in phase 3"
        rustdoc :2847-2850  "as an inline expression this authority had no signature to widen and
                             no callers to enumerate, so extraction is a PRECONDITION of widening
                             rather than a second mechanic"
        CTRL read 6 tag :2858-2864
  → crates/engine/src/game/derived_views.rs:2778-2825
    stack_entry_detail's StackEntryDisplay literal; the controller field-init
        :2801-2803  CTRL read 3 tag
        :2804       controller: match announcement_window_controller(state, entry) {
        :2805       Some(c) => c,
        :2806-2822  CTRL read 3 tag + DEFERRED(phase 3) + the clippy MEASURED note
        :2823       None => entry.controller_for_unwidened_representation(),
  → crates/engine/src/types/game_state.rs:21973-21975
    the bridge; rustdoc :21962-21973 "THE ONLY ADMISSIBLE REPAIR OF THIS FUNCTION IS ITS DELETION,
    once the last destination has widened"
  → crates/engine/tests/integration/stack_entry_controller_classification_census.rs
    :980-993 READER_NEEDLES (5) | :2477 FORBIDDEN | :3508-3522 term_3_head_defects | :3298+ no-totaling arm
  → crates/engine/tests/integration/spell_controller_is_derived.rs:2320-2331
```

**What the trace tells me, and it is the plan's spine:** phase 1 proved the pattern — *extract the
authority, give it an `Option` return, declare the `None` arm unreachable-at-this-phase in code,
defer the destination's widening.* 3-i is the mirror step: *widen the destination, let the
authority's `Option` flow straight through, delete the bridge that stood in for the absent arm.*
The projection's own tag states the terminus (`derived_views.rs:2811-2812`): *"When
`StackEntryDisplay.controller` widens, this arm and the bridge both disappear."* **3-i does not
invent a pattern; it completes one.**

### 3.2 Traced feature #2 — `ReplacementCondition::FirstTokenCreationEachTurn.active_player_req`

The existing art for D-SERDE-SHAPE's branch (now **U2**), for V-C1-DISP's literal-expected-value
discipline, and for the two serde facts the *display* side rests on.

```
ReplacementCondition::FirstTokenCreationEachTurn
    active_player_req: Option<ControllerRef>, #[serde(default, skip_serializing_if = "Option::is_none")]
  → crates/engine/tests/integration/deterministic_game_state_serde.rs:2717-2745
    fn first_token_creation_each_turn_turn_scope_round_trips_and_reads_the_superseded_shape
      :2721-2722  Some(You) round-trips with the key PRESENT
      :2723-2726  None OMITS the key; "this assertion alone reds with `\"active_player_req\": null`"
      :2727-2736  a payload carrying the superseded required key still loads; "It does not red on
                  dropping `#[serde(default)]` — serde resolves a missing `Option<T>` to `None`
                  regardless, so that attribute is carried for consistency with the three sibling
                  hosts rather than for back-compat"
      :2740-2744  asserted against a LITERAL serde_json::json!(..), never a re-serialization
```

**Both serde facts the display side rests on are pinned by this repository's own test prose**, so
no serde *version* fact is borrowed for D-SERDE-SHAPE. And the third property's closing sentence is
the **second in-repo precedent** for retaining `#[serde(default)]` beside a `skip_serializing_if`
purely for struct consistency.

### 3.3 Traced feature #3 — `StackObjectDto.owner_id`, the foreign-protocol absence encode

```
crates/manabrew-compat/src/lib.rs:3062  pub fn encode_player_id(id: PlayerId) -> String
                                            { format!("player-{}", id.0) }
  → :3590 StackObjectDto { ... }
      :3593-3597  CTRL read 3 tag — phase 3 "owns choosing the encoding this protocol's own schema
                  already uses for an unanswerable id field"
      :3598       controller_id: encode_player_id(entry.controller_for_unwidened_representation()),
      :3599-3602  the SIBLING FIELD'S WARRANT, read verbatim: "Owner and controller diverge under
                  CR 109.4 / stolen spells, so this reads the source object rather than reusing
                  `controller`. A source outside the viewer's state leaves it empty, which is
                  upstream's own default for the field."
      :3603-3605  owner_id: source.map(|object| encode_player_id(object.owner)).unwrap_or_default(),
```

So `""` is the foreign schema's **documented absence spelling, already in use in this very struct
literal, and it is not a seat.** **The warrant transfers the VALUE and NOT the SPELLING, and that
distinction is load-bearing:** `owner_id` reaches `""` through `.unwrap_or_default()` — a verbatim
`FORBIDDEN` token (census `:2477`), green today only because its line names **no reader needle**,
so `forbidden_totaling` returns early. `controller_id`'s line **does** name one. **3-i adopts
`owner_id`'s `""` and refuses `owner_id`'s spelling.**

### 3.4 Traced feature #4 — `PendingManaAbility::chosen_tappers`: **the charter's (γ), already built, in the same file, on the same production restore path**

The charter's (γ) is *"missing is still refused; `null` decodes to `None`"* — exactly the semantic
this feature implements, and the repository records the mechanism as **MEASURED**.

```
crates/engine/src/types/game_state.rs:10897-10915   the rustdoc, read verbatim:
    "Deserializes [`PendingManaAbility::chosen_tappers`] as a REQUIRED `Option<Vec<ObjectId>>`:
     `null` is the legal *unanswered* state, an array is the answered one, and an ABSENT field is
     a hard error."
    "⚠ MEASURED: this function is the mechanism, not decoration. Dropping `#[serde(default)]` does
     NOT make an `Option` field required — `serde_derive` routes a missing field through
     `serde::__private::de::missing_field`, whose deserializer answers `deserialize_option` with
     `visit_none`, so the field would still decode to `None` … Once a field carries a
     `deserialize_with`, `serde_derive` emits a direct `Error::missing_field` instead."
  → :10916-10922   fn deserialize_required_chosen_tappers<'de, D>(deserializer: D)
                       -> Result<Option<Vec<ObjectId>>, D::Error>
                   { Option::<Vec<ObjectId>>::deserialize(deserializer) }      — three lines
  → :11009-11010   #[serde(deserialize_with = "deserialize_required_chosen_tappers")]
                   pub chosen_tappers: Option<Vec<ObjectId>>,
                   — NO `#[serde(default)]`, NO `skip_serializing_if`, by its rustdoc at :10999-11008
  → :46527-46618   fn chosen_tappers_pre_option_wire_shape_is_rejected  — THE PINNING TEST, and it
                   runs through `PersistedGameState`, the fence's OWN untrusted production arm:
      leg 1  the ANSWERED value round-trips as `Some(vec![])`  — the reach-guard, asserted FIRST,
             under its own rustdoc: "without it, 'rejects the old shape' would also be satisfied by
             a fixture that fails to deserialize for some unrelated reason"
      leg 2  `None` is SERIALIZED as `Value::Null`, asserted with `.as_object().get("chosen_tappers")`
             and NOT `Value` indexing — its own comment: "indexing a MISSING key also yields
             `Value::Null`, which would make this probe vacuous against exactly the
             `skip_serializing_if = \"Option::is_none\"` it exists to refuse"
      leg 3  :46607  let mut legacy_omitted = answered_zero;        <-- A FIXTURE THAT DECODES
             :46608-46611  ["waiting_for"]["data"]["resume"]["ManaAbility"]
                             .as_object_mut().expect(..).remove("chosen_tappers")
                                                         <-- a NAVIGATED removal, not a root one
             :46612  from_value::<PersistedGameState>(legacy_omitted).expect_err(..)
             :46615  omitted_error.to_string().contains("chosen_tappers")
  → :46629-46641   the sibling rustdoc, restating the same fact from the other side
```

**Five things this trace settles, and the fifth is new in revision 2 (MG2).** (1) The charter's
(γ) is **implementable in one attribute plus a three-line function**, not via `Option<Option<T>>` or
a pre-inspecting `deserialize_with`. (2) The serde-derive fact it needs is **measured and recorded in
this repository, in this very file** — not a borrowed version fact. (3) The test shape
V-FENCE-ADMIT needs already exists, **including its reach-guard-first ordering and its
`.get()`-not-indexing vacuity guard**. (4) `None` must be serialized, never skipped — which is
independently why **(β) is excluded** (§4.1 ground 5). (5) **The borrowed test's discriminating power
comes from a DIFFERENTIAL, not from its error token**: the fixture is `answered_zero`, a payload that
*decodes*, and the removal is **navigated into the owning object** before the `expect_err`. Revision 1
summarised leg 3 as *"`.remove("chosen_tappers")` + `expect_err`"* and that summary is what dropped
the property. **The token assertion is sound there only because `chosen_tappers` is unique** — and
`controller` is not (§1.2: 33 required declarations, 32 of them not the fence's), which is MG2.

### 3.5 Traced feature #5 (NEW in revision 2) — `FormatConfig`: a field-level `deserialize_with` living under `#[serde(remote = "Self")]`

This is MG3's art, and it is what turns A6 from UNMEASURED into MEASURED. **Two files from the one
3-i is editing.**

```
crates/engine/src/types/format.rs:555   fn deserialize_range_of_influence<'de, D>(…)
  → :592   #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    :593   #[serde(remote = "Self")]                      <-- THE SAME CONTAINER ATTRIBUTE
    :594   pub struct FormatConfig {
    :609   #[serde(default, deserialize_with = "deserialize_range_of_influence")]
           pub range_of_influence: Option<Box<RangeOfInfluenceConfig>>,
                                                          <-- A FIELD-LEVEL deserialize_with UNDER IT
  → :676-692  the architecture rustdoc, read verbatim: "`#[serde(remote = \"Self\")]` on
    `FormatConfig` above generates this type's normal derived field-by-field (de)serialization as
    plain inherent `FormatConfig::serialize`/`FormatConfig::deserialize` functions (not the
    `Serialize`/`Deserialize` trait impls, which are instead hand-written here) — the standard serde
    idiom for 'derive, then validate before accepting,' with zero duplicated field declarations."
  → :694+   impl Serialize for FormatConfig { … Self::serialize(self, serializer) }  — the delegating
            pair, structurally identical to the fence's at game_state.rs:21411-21425
```

**What it settles and what it does not.** It settles that a field-level `deserialize_with`
**composes with, and is honoured under, `#[serde(remote = "Self")]`** — on a struct whose
delegate-then-validate architecture is the fence's own, described in those terms by its own rustdoc.
**It does not settle the missing-field branch**, because `:609` carries `default` alongside; that
branch is pinned separately on `chosen_tappers` (§3.4, `⚠ MEASURED` in-repo). **The two traces
together discharge A6**, and that is why A6 is MEASURED in §10 and why the shadow-struct fallback
ladder is gone from §7 step 3.2.

---

## §4. THE DECISIONS 3-i OWNS

### 4.1 **D-FENCE-ADMIT — DECIDED: the charter's (γ), AS DEFINED.** `Option<PlayerId>` + a field-level `#[serde(deserialize_with = …)]` with no `default`: **a missing key is refused; `null` decodes to `None`.**

The charter attributes this decision to this plan, enumerates α/β/γ, declines to pick, and rules
that **silence is a defect and (α)-by-omission is the one outcome ruled out** (`:991-993`). I decide
it here, on stated grounds, V-FENCE-ADMIT asserts it, and **the case against it is written out in
full below** — disclosure does not buy correctness, but its absence is a defect.

**THE DECISION: route (i) — the charter's (γ) exactly as the charter defines it at `:989`:
*"missing is still refused; `null` decodes to `None`."***

**Round 2 audited this decision's truth table row by row and found all four rows correct, and found
the lead ground sound.** It is carried unchanged below, with its measured premises re-stated.

#### The grounds, each measured

**1. LEAD GROUND — only (γ)-as-defined leaves the chartered 3-ii row V-RT3 true.** V-RT3 (charter
`:1305`, read verbatim) requires **both** that *"the fence round-trips in **both** shapes"* **and**
that *"a forged payload omitting `controller` does **not** compare equal to a legitimately captured
controllerless fence under whichever branch 3-i chose."* The second leg **presupposes the
missing-vs-`null` classes are distinguishable.** Measured truth table, from the struct body, the
whole-struct **derived `PartialEq`** (`game_state.rs:21348`), and `matches_captured_entry` =
`self == &Self::capture(entry)` (`:21545-21547`):

| branch | a legitimately captured controllerless fence serializes as | a forged payload OMITTING `controller` decodes to | V-RT3 leg (a) both shapes round-trip | V-RT3 leg (b) forgery ≠ legitimate capture |
|---|---|---|---|---|
| **(α)** bare `Option`, no attribute | `"controller": null` | `None` | ✅ | ❌ **FALSE** — the forgery is `None`, the legitimate capture is `None`, the derived whole-struct `PartialEq` compares them **EQUAL** |
| **(β)** `default, skip_serializing_if` | **key absent** | `None` | ✅ | ❌ **FALSE, and worse** — the legitimate capture's own serialization omits the key, so forgery and legitimate payload are **byte-identical** |
| **(γ) as defined** | `"controller": null` | **REFUSED** (`missing_field`) | ✅ | ✅ **TRUE** — the forgery never decodes, so it cannot compare equal; and `null` is the legitimate capture's own encoding, so it round-trips |
| revision 0's stricter arm | `"controller": null` → then **refused on decode** | REFUSED | ❌ **FALSE** — the legitimate capture cannot survive its own round-trip | mooted by refusing both classes |

**So (γ)-as-defined is the only branch of the three under which a frozen 3-ii charter row is
discharged as written** — with **L8's correction, which revision 2 makes**: leg (b) is
*discharged* under (γ) in the sense that **it is not falsified**, and 3-ii must write it as a
**refusal assertion, not as the comparison the row's prose names** (§6.10's handoff paragraph).
(α) and (β) do not merely weaken leg (b) — they make it a **false** assertion, which hands 3-ii a
row it can satisfy only by re-writing a frozen charter row. That is route (iii)'s concession
arriving by a different door.

**2. The mechanism is existing art in the same file, on the same production restore path, and the
serde-derive fact it needs is recorded in-repo as MEASURED.** Full trace at §3.4.
`PendingManaAbility::chosen_tappers` (`game_state.rs:11009`) is
`#[serde(deserialize_with = "deserialize_required_chosen_tappers")] pub chosen_tappers:
Option<Vec<ObjectId>>` with **no `default` and no `skip_serializing_if`**, whose helper
(`:10916-10922`) is literally `Option::<Vec<ObjectId>>::deserialize(deserializer)`, under a rustdoc
that states 3-i's exact semantic verbatim and the generated-code fact that makes it work, prefixed
**⚠ MEASURED**. So the one serde-derive behaviour (γ) depends on is **not borrowed, not a version
fact, and not my reading of serde** — it is this repository's own recorded measurement, in the file
3-i is already editing, pinned by a test that runs through `PersistedGameState`.

**3. Field-level serde attributes compose with this struct's `#[serde(remote = "Self")]`, and a
field-level `deserialize_with` SPECIFICALLY does — MEASURED IN-REPO, which is MG3's repair.**
`#[serde(remote = "Self")]` sits at `:21349` (derive `:21348`); `target_pins` at `:21359-21360`
carries `#[serde(default, skip_serializing_if = "Vec::is_empty")]` **under that container
attribute**, and the legacy-pin normalization test (`:47744-47789`) depends on it being honoured.
**And the residual conjunct is no longer residual:** `crates/engine/src/types/format.rs` carries
`#[serde(remote = "Self")]` at `:593` on `pub struct FormatConfig` (`:594`) and, at **`:609`**,
`#[serde(default, deserialize_with = "deserialize_range_of_influence")]` — **a field-level
`deserialize_with` under that exact container attribute**, on a struct whose own rustdoc (`:676-692`)
describes the fence's delegate-then-validate architecture in terms, with the same delegating
`Serialize`/`Deserialize` pair below it (§3.5).

> **The honest caveat, carried because neither instance suffices alone.** `format.rs:609` carries
> `default` **alongside** `deserialize_with`, so it proves the attribute **composes and is
> honoured** under `remote` — **not** the missing-field branch. The missing-field branch is pinned
> separately, in-repo, on `chosen_tappers` (`game_state.rs:10897-10915`, `⚠ MEASURED`), and that
> record turns on field-level and container-level `default`, **not** on `remote`. **The two together
> discharge A6**, and neither alone does. **A6 is therefore MEASURED (§10), and the costed
> shadow-struct fallback ladder revision 1 carried is DROPPED.**

**4. The widening's DIRECTION differs at the two serde surfaces, and the asymmetry is a design
constraint rather than an observation.** Round 1 verified the direction claim **TRUE at both
surfaces** and I re-read both:
- At `StackEntryDisplay.controller` (`derived_views.rs:133-134`, `#[serde(default)]`, no container
  default, `PlayerId` derives `Default`) a missing key decodes today to **seat 0** — a *real seat*.
  The mirror's own comment names that as the defect (`types.ts:2310-2311`, read verbatim:
  *"optional because `PlayerId::default()` is a real seat rather than a sentinel, so a missing value
  must fall back to `entry.controller`, not seat 0"*). Widening there **replaces a wrong answer with
  absence** — a strict improvement.
- At `StackResolutionEntryFence.controller` (`:21353`, no attribute; custom `Deserialize` at
  `:21417-21425` delegating then normalizing **pins only**) a missing key is today
  `missing_field("controller")`. Widening there **replaces a refusal with absence** — a strict
  loosening.

**And the two surfaces' attributes are forced in opposite directions by two further measured
facts:** the display field must **not** emit `null`, because its mirror `controller?: PlayerId` is
`PlayerId | undefined` under `"strict": true` and `null` silently breaks it (D-SERDE-SHAPE, §4.2);
the fence **must** emit `null`, because that is the discriminator V-RT3 needs — **and the fence has
no mirror at all**, measured (`git grep -n "StackResolutionEntryFence\|ResolvedStackPushReplayInvariantError\|UnknownController"
-- client crates/engine-wasm` → **exit 1**). So the same mechanic takes two different serde shapes
for two measured reasons, not for taste. **This is why D-SERDE-SHAPE and D-FENCE-ADMIT are SEPARATE
UNITS (U2 and U3) in §6.2** — an axis forced in opposite directions at two destinations is not one
axis, and after round 2's blocking finding that principle is applied **consistently** rather than
only to the fence.

**5. (β) is excluded by this repository's own recorded reasoning, not only by argument.**
`chosen_tappers`' pinning test asserts `None` is emitted as `Value::Null` under the message
*"a `skip_serializing_if` here would re-emit the pre-68 omitted shape this break exists to reject"*
(`:46600-46604`), and its sibling rustdoc records *"`None` is therefore always written on the wire
(as `null`), never elided"* (`:11002-11003`). Transposed to the fence: a `skip_serializing_if` here
would make the legitimate controllerless capture's own serialization **byte-identical** to the
forgery V-RT3 asks 3-ii to refuse. I adopt the charter's own reason-against-(β) and add this one.

**6. The surface is the untrusted decode arm, and the file already treats refusal there as
load-bearing.** `impl Deserialize for PersistedGameState` (`:16625-16642`, read) deserializes to a
`serde_json::Value` and, with no `state` key, dispatches to `decode_persisted_resolution_state` →
`Self::Raw`; `StackResolutionSession.entries: Vec<StackResolutionEntryFence>` (`:21571`) rides in
it, and the session is a serialized field of the state — **`:23779-23781`, re-read in revision 2
because MG2's vehicle needs its wire key**: `#[serde(default, skip_serializing_if = "Option::is_none")]
pub stack_resolution_session: Option<StackResolutionSession>`, **no rename**, so the JSON key is the
field name and `Some(_)` emits it. The fence's own tests assert refusal of **ambiguous** (`:47781`)
and **forged** (`:47788`) payloads. **And `chosen_tappers`' pinning test decodes through
`PersistedGameState` itself**, so V-FENCE-ADMIT's fixture technique is already proved on this exact
path.

**7. The CR ground — and MG6's repair is applied here, in the ground itself.** **CR 400.7**, verified
in this worktree's copy (md5 `89cb0227…`) as number + sentence: *"An object that moves from one zone
to another becomes a new object with no memory of, or relation to, its previous existence."* The
fence's rustdoc (`:21340-21343`) uses it for **entry-locality** — *"a complete, entry-local snapshot
used to prove that a later stack entry is the same entry authorized when a resolution session
began"*, which *"never rebinds a departed source through the live object map (CR 400.7 / CR
113.7a)."*

> **MG6 REPAIRED: CR 400.7 licenses the fence's ENTRY-LOCALITY and says NOTHING about decode
> admission.** Revision 1 placed that sentence directly above a conclusion about **wire payloads**
> (*"so a payload that OMITS the controller is not a weaker fence — it is a different entry"*). That
> is a verified citation put to an unlicensed use, and it is the same defect revision 1 correctly
> avoided for the replacement citations (§6.11: *"not a rule the CR states"*). CLAUDE.md bears
> directly: *"Do not annotate boilerplate, serialization, or plumbing — only code that implements a
> game rule."* **The annotation is split**: 400.7 annotates entry-locality, where the fence's own
> rustdoc already cites it; the **admission** is warranted by the **whole-struct derived `PartialEq`
> at `:21348`** plus **V-RT3's second leg**, with no CR number attached. The engine-side
> justification is unchanged in substance — an identity proof should not acquire a **forgeable** new
> input shape as a side effect of a representation widening — it simply stops being attributed to a
> rule that does not state it.

**8. Nothing else refuses, so under (α)/(β) the loosening is silent.** The custom `Deserialize`
normalizes pins only; no attribute on `entry_id`/`source_id`/`controller`/`provenance`; and **no
test pins the old refusal** — asked as an absence with the paired positive I supplied (§1.2).
**No suite goes red on (α).** Route (i) makes the admission *asserted* rather than silent, which is
the charter's actual requirement.

**9. T2 impact: none** — `game_state.rs` is path #1 of nine. **T1 impact: D-FENCE-ADMIT is U3 of
four units**, reported as such in §6.2. **T1 = 4 does not re-fire the conjunction at T2 = 9.**

#### The one real cost of (γ) inside the census, measured, and the executable constraint it imposes

The field attribute's **helper function** lives in `game_state.rs`, the census's **declaring file**,
where the defining-module key walks `.controller` field-token reads. Measured from
`defining_module_occurrences`' body:

```rust
let recv = &code_half[s..at];
let base = recv.rsplit('_').next().unwrap_or(recv);
if matches!(base, "entry" | "top" | "stack_entry" | "self") { n += 1; }
```

The key admits a `.controller` hit **only** when the receiver's final `_`-segment is `entry`, `top`,
`stack_entry` or `self`. For `Key::DefMod` **a tag cannot rescue a member** — the only escape is an
`EXEMPT_DEFINING_MODULE` entry keyed on the **enclosing fn name**, and adding one would falsify that
roster's own stated identity rule (census `:789-792`, `:1325-1330`), which is §12-out-of-bounds.

> **EXECUTABLE CONSTRAINT, load-bearing, and under route (i) it is WEAKER than under revision 0's
> branch: the helper `deserialize_fence_controller` performs NO field read at all** — its body is
> `Option::<PlayerId>::deserialize(deserializer)`, which names no receiver and no `.controller`
> token, so it adds **no** defining-module-key member by construction rather than by a naming
> discipline. **The existing `let mut fence = …` binding in the custom `Deserialize` must still keep
> a name whose final `_`-segment is NOT `entry`, `top`, `stack_entry` or `self` — keep `fence`** (it
> is pre-existing, and renaming it for readability would red
> `every_population_member_carries_a_classification` unconditionally). Independent confirmation that
> this is the live rule and not my reading of it: `game_state.rs:47676` is
> `assert_eq!(fence.controller, PlayerId(0));` in a **non-exempt** inline test fn and the census is
> **green at this base**, which is only possible if `fence` is unadmitted. **A3 is MEASURED, not
> unmeasured** (§10).

#### THE CASE AGAINST ROUTE (i), WRITTEN OUT IN FULL

- **"It rests on a serde-derive code-generation detail, and a plan should not."** **This was the
  strongest objection and it is weaker than in revision 1.** Answer, in three parts. (a) The detail
  is **measured and recorded in-repo, in this file**, with an `⚠ MEASURED` marker and a live field
  depending on it. (b) V-FENCE-ADMIT asserts **both** legs, so if the detail is wrong the test reds
  **loudly at 3-i's own gate**; the failure mode is a red test, never a silent admission. (c) The
  composition conjunct that revision 1 labelled unmeasured is now **measured in-repo**
  (`format.rs:593`/`:609`, §3.5) with its caveat, so there is **no remaining unmeasured conjunct in
  this ground** — which removes the part of this objection that revision 1 could only answer with a
  fallback ladder.
- **"It adds behaviour to a sub-phase whose Goal says no behaviour changes."** Answer: the Goal
  (charter `:731-737`) already names *"one admission DOES widen, at exactly one surface, and it is
  named rather than assumed away: see D-FENCE-ADMIT."* Under route (i) the **missing-key** admission
  does not widen at all (it stays `missing_field`, same constructor, same argument); the **`null`**
  admission does. So the carve-out still has a subject and it is the **narrower** of the two.
- **"A `null`-admitting fence is an input class an identity proof never had to admit."** **Answer:
  TRUE, and it is the honest cost — but round 2 measured it as the CONSERVATIVE direction, which
  revision 1 did not know.** Today `"controller": null` is a decode error; after route (i) it decodes
  to `None` on the untrusted arm, and nothing refuses it until phase 4's chokepoint. **BORROWED FROM
  ROUND 2, labelled at this point of use and NOT re-run by me:** the fence's only consumer is
  `matches_captured_entry`, and all three production call sites are **fail-closed on mismatch** —
  `engine.rs:1117-1130` returns `Err(ActionNotAllowed)`, `engine.rs:11048-11052` yields `None` via
  `fenced_prefix.next()?`, and `engine_resolve_batch.rs:665-666` returns `false` from an `.all(..)`.
  Since `capture` is total at 3-i (`by_default_controller()` returns `Some(_)` unconditionally), **an
  admitted `null` fence can only DENY a resolution session, never FORGE a match.** So the cost is a
  possible availability loss on a payload no legitimate producer emits, not an authorization bypass —
  **a weaker objection than revision 1 stated**, and I say so rather than leaving the stronger
  version standing unanswered. It is admitted deliberately, for one reason: it is the **only**
  encoding under which a legitimately controllerless capture can survive its own round-trip (V-RT3
  leg (a)). 3-i can produce no such capture, so the first board on which the class is reachable is
  **3-ii's**, with the enforcing gate at **phase 4**. Route (ii) avoids this cost only by widening
  the **missing-key** admission instead, which is strictly worse: that is the **forgeable** class.
- **"The charter cautioned against a posture change on an untrusted path before phase 4's gate
  exists."** Answer: that caution reads against a recommendation to **tighten**. Route (i) does not
  tighten the missing-key class — it preserves `missing_field` with the same constructor and the same
  argument, so the error text is unchanged and therefore **assertable** — and it loosens only the
  `null` class. **If a round-3 reviewer rejects that reading, the named fallback is route (ii):
  (α) + V-FENCE-ADMIT asserting the widened admission explicitly**, which round 1 affirmed satisfies
  the charter (`:991-993` rules out only α-by-omission). **What route (ii) costs, recorded because a
  fallback should not look free:** V-RT3's leg (b) becomes a **false** assertion, so 3-ii must either
  re-write a frozen charter row or discharge it another way, and phase 4's restore row loses the
  measurement §11 item 3 says gives it a subject. I do not prefer it, on grounds 1–9. **Note that
  this is the ONLY remaining fallback for this decision** — A6's ladder is gone, because A6 is
  measured.
- **"Two of the grounds are mine rather than any document's."** True of ground 4's sharpened form and
  of ground 5. Both are measured and both are cited to the code that measures them.

### 4.2 **D-SERDE-SHAPE — DECIDED: `#[serde(default, skip_serializing_if = "Option::is_none")]`** on `StackEntryDisplay.controller`, mirror type unchanged. **This is U2 of four (§6.2).**

The charter recommends this branch and rules it charter-altitude. I adopt it, with two measurements
the charter does not have, **and with N6's population named at every point of use.**

1. **An existing in-repo test already executes the missing-key leg for this exact field.** At
   `derived_views.rs:6302-6304`:
   ```rust
   let legacy: StackEntryDisplay =
       serde_json::from_str(r#"{"source_name":"Spell","kind_label":"Spell"}"#)
           .expect("legacy display payload deserializes");
   ```
   A payload **with no `controller` key**, decoding today to seat 0 and after the widening to
   `None`. It asserts nothing about `controller`, so it **passes unchanged under every branch** —
   and it is the live decode reach-guard V-SERDE-SHAPE wants, already in the tree, in a file already
   in scope. **No new fixture is needed for that leg.**
2. **The reason for retaining `default` has in-repo precedent beyond the struct's convention.**
   After the widening `default` is genuinely redundant (serde resolves a missing `Option<T>` to
   `None` regardless — `deterministic_game_state_serde.rs:2731-2732`). The repo already faced and
   answered this: the same rustdoc, two lines on, says that field's `default` *"is carried for
   consistency with the three sibling `active_player_req` hosts rather than for back-compat."*
   **Same situation, same answer, measured.**

**N6's populations, each named where it is used, all three re-run (CMD-OPT):**

| population | count | what it warrants |
|---|---|---|
| `StackEntryDisplay`'s **`Option`-BEARING** fields (5 plain `Option<T>` + `printing: DisplayOnly<Option<SharedPrinting>>`) | **6**, and **6 of 6** carry `default` + a `skip_serializing_if` | the struct's **convention**, which is what D-SERDE-SHAPE's branch conforms to |
| `StackEntryDisplay`'s **plain `Option<T>`** fields | **5** | the **siblings** the field's rustdoc sentence names after the widening (`controller` becomes the sixth plain `Option<T>`) |
| the **bare `#[serde(default)]`** count | **1**, and it sits on `controller` | that `controller`'s current attribute is a **singleton**, not house style |

Both figures are true of **different** populations. Every point of use below and in §7 names which.

**Mirror consequence:** `None` serializes as an **absent key**, which `controller?: PlayerId`
(`types.ts:2312`) already expresses correctly under `"strict": true`. **The mirror's type needs no
change.** Its rustdoc at `:2309-2311` does: its stated reason for the optionality becomes the
**wrong reason**. A doc-only edit is still an edit to the path under reading X. **T2(3-i) = 9 either
way.**

**Decode consequence, stated as type-caused (§9/B4):** a missing key goes from `PlayerId(0)` to
`None`. **Caused by the type widening, not by the attribute** — dropping `default` would not change
it. And it is the direction `types.ts:2310-2311` already wanted.

**The deliberate divergence from §4.1 is the point of ground 4, and in revision 2 it is also the
reason D-SERDE-SHAPE is its own unit:** the display field takes `skip_serializing_if` **because** its
mirror cannot hold `null`; the fence refuses it **because** `null` is its discriminator and it has no
mirror. Two destinations, one mechanic, **opposite** attributes, both measured — which is exactly the
criterion revision 1 used to split the fence off, now applied to this surface too.

### 4.3 The four rendered-absence spellings — DECIDED, as a named vocabulary plus one uniform structural rule. **The vocabulary is U4 of four (§6.2); the hoist shape is U1's.**

#### 4.3.1 **D-ABSENT-VOCAB — every absent spelling is a named `const` at its destination.**

Revision 0 specified the absent spellings as **inline literals in unreachable match arms with no
shared constant**, which round 1 correctly found has **no production reach**. Repaired by naming each
spelling:

| constant | value | declared in | consumed at |
|---|---|---|---|
| `ABSENT_CONTROLLER_LABEL` | `"no controller"` | `crates/engine/src/types/game_state.rs`, beside `by_default_controller` (**path #1**) — `pub` | `crates/engine/src/game/scenario.rs` **and** `crates/phase-llm/src/render/game.rs` |
| `ABSENT_CONTROLLER_FINGERPRINT` | `"none"` | same place, beside the label, so the deliberate non-uniformity is visible **at the point of declaration** — `pub` | `crates/phase-llm/src/game_decision.rs` |
| `ABSENT_CONTROLLER_ID` | `""` | `crates/manabrew-compat/src/lib.rs`, beside `owner_id`'s warrant (**path #6**) — file-private | the `StackObjectDto` encode in that file |

**Three consequences, each of which is why this is the right shape rather than a tidy-up:**

1. **The two human-facing renders share ONE constant, so "two human-facing renders, one absence
   word" stops being an assertion and becomes STRUCTURAL.** Measured feasibility: both
   `crates/phase-llm/Cargo.toml` and `crates/manabrew-compat/Cargo.toml` carry
   `engine = { path = "../engine", package = "phase-engine" }`, and both consuming files already
   import from that exact module (`use engine::types::game_state::GameState;` at
   `render/game.rs:15` and `game_decision.rs:13`), so each consumption is **one token added to an
   existing `use` line**.
2. **Every absent-arm string literal leaves every scanned window** (MG3-of-round-1's first half,
   §4.3.3).
3. **The 3-i assertion pins the PRODUCTION CONSTANT'S VALUE** — and, per **L10**, *that and no more*:
   it does **not** pin that any render still consumes it. The consumption assertion is
   `DEFERRED(phase 3-ii)`, and the row says so (§6.10).

**Where the vocabulary lives, and why not a new file.** `ABSENT_CONTROLLER_LABEL` and
`ABSENT_CONTROLLER_FINGERPRINT` are declared in `game_state.rs` **beside `by_default_controller`**,
because the vocabulary is the rendering counterpart of that accessor's `None`. A dedicated module
would be a **tenth scope path**; T2 would become 10 (margin 3, conjunction still FAILS), but it
would contradict the frozen charter's §6 figure for no architectural gain. **T2 stays 9.** Measured
census-safety: a `pub const ABSENT_CONTROLLER_*` carries **no `.controller` field token** (no dot, no
receiver), so it joins no defining-module-key population — and the census already plants the paired
negative proving *"the bridge's own name is not a field-token access"*.

**`manabrew`'s `""` stays in `manabrew-compat`, deliberately.** It is a **foreign protocol schema's**
documented default, not engine vocabulary; putting it in the engine would make the engine declare a
manabrew-schema fact, and its warrant lives three lines from its use (`owner_id`'s comment). The
split is the layering: **engine owns the absence words it renders; the adapter owns its protocol's
absence encoding.**

#### 4.3.2 **THE UNIFORM RULE, carried:** at every destination that is not a field, hoist the absence decision into a `let` whose initializer is an explicit `match` on `entry.by_default_controller()`, immediately above the expression that consumes it.

```rust
// <the term-3 tag, rewritten, ending on the line DIRECTLY ABOVE the reader line>
let <name> = match entry.by_default_controller() {
    Some(seat) => <the present render, byte-identical to today's>,
    // DEFERRED(phase 3-ii): unreachable at this phase — `by_default_controller()`
    // returns `Some(_)` unconditionally while `StackEntry.controller` is a bare
    // `PlayerId`; the first board that can reach this arm is phase 3-ii's.
    None => <the named absence constant>.to_string(),
};
```

**Unit attribution, stated because §6.2 now turns on it:** the **hoist shape** — that a non-field
destination consumes the widened `Option` through an explicit `match` in a `let` — is **U1's**, a
consequence of the type widening and independent of which word the absent arm uses. The **word** is
**U4's**. The two are separable: U4's three spellings could each change with the hoist shape fixed,
and the hoist shape could change with the spellings fixed.

#### 4.3.3 The five constraints — **constraint 3 restated, with its derivation and L12's independence caveat**

1. **The terminating `;` of a `let` is compiler-MANDATORY.** `expression_end` (census `:2916-2930`,
   read in full) returns `Some(at)` on a `,`/`;` at depth 0 or on a closer taking depth below 0. A
   `let` statement's `;` therefore **always** supplies the boundary, so `ChainTail.limit == None` and
   the window is **COMPLETE by construction**. An inline `match` in a struct literal relies on a
   trailing `,` that is *rustfmt convention, not compiler-enforced*. Verified against
   `chained_tail_within:3047-3080`. **This is what closes §5.5's open limit (§5.2).**
2. **It keeps the scanned window free of neighbours.** Measured hazard: three lines below the
   manabrew destination, `owner_id` ends `.unwrap_or_default(),` (`manabrew-compat/src/lib.rs:3603-3605`,
   **live**) — a verbatim `FORBIDDEN` token. A missed boundary would drag it into `scanned` and red
   `no_reader_line_totals_the_option_into_a_seat` **for the wrong reason.** The `let` placed **above
   the `StackObjectDto {` literal** bounds the window to the match itself and keeps `owner_id` out.
3. ~~**It keeps the window free of string literals.**~~ **FALSE AS WRITTEN — round 1's Material Gap 3,
   adopted in full.** The hoisted `let`'s initializer **is** inside the scanned window, and at the
   scenario destination the present arm is `format!("by P{}", seat.0)` — a format-string literal
   **inside** that window. Measured: `expression_end`'s body is a bare depth walk over
   `char_indices()` with **no quote handling at all** (literal-blind); `code()`
   (`crates/engine/src/source_census.rs:82`, via `code_span:61`) strips only comment halves, and its
   own rustdoc says so — *"a string literal quoting the defect … is still scanned, and would ADD a
   hit."*

   > **CONSTRAINT 3, RESTATED and DERIVED: inside a hoisted `let`'s `match`, `expression_end`'s depth
   > is ≥ 1 at every point within the arms, so a `,` or `;` inside a string literal CANNOT forge a
   > boundary. The only fail-open residue is an UNBALANCED CLOSING DELIMITER inside a literal. The
   > binding constraint on the absence vocabulary is therefore: no present or absent spelling in a
   > hoisted arm may carry an unbalanced `(`/`)`/`[`/`]`/`{`/`}`.**

   **Derivation, from the bodies read.** `chained_tail_within` (`:3047-3080`) sets
   `let mut depth = 1i32;` under its own comment *"DEPTH STARTS AT 1, not 0: every reader needle ends
   with `(`, so `reader_end` sits INSIDE the reader call's own parens"*. The window opens `) {`: depth
   1 → `)` → 0 → `{` → 1. **So after the match's opening brace depth is 1, and every arm interior is
   at depth ≥ 1.** `expression_end` returns a boundary **only** on `,`/`;` at depth **0**, or on a
   closer taking depth **below 0**. Hence the comma inside `format!("by P{}", seat.0)` (depth 2) and
   each arm's own trailing comma (depth 1) are non-boundaries, and the boundary lands on the `let`'s
   compiler-mandatory `;` after `}` returns depth to 0.

   **Round 2 verified this restatement against the function bodies and confirmed the residue claim in
   BOTH directions** — an unbalanced **closer** inside a literal fail-**opens** (premature boundary),
   an unbalanced **opener** over-reaches and fail-**closes** (false red or `ReachedScanLimit`) — and
   that the constraint correctly forbids both. **Labelled BORROWED from round 2 for the
   both-directions half; the depth derivation itself I re-read.**

   **What the restatement buys, concretely.** After D-ABSENT-VOCAB the windows carry **exactly one
   string literal at exactly one destination**:

   | destination | present arm | absent arm | literals left in the window |
   |---|---|---|---|
   | `manabrew-compat/src/lib.rs` | `encode_player_id(seat)` | `ABSENT_CONTROLLER_ID.to_string()` | **none** |
   | `crates/engine/src/game/scenario.rs` | `format!("by P{}", seat.0)` | `ABSENT_CONTROLLER_LABEL.to_string()` | **`"by P{}"`** — audited below |
   | `crates/phase-llm/src/render/game.rs` | `seat_label(seat, viewer)` | `ABSENT_CONTROLLER_LABEL.to_string()` | **none** |
   | `crates/phase-llm/src/game_decision.rs` | `seat.0.to_string()` | `ABSENT_CONTROLLER_FINGERPRINT.to_string()` | **none** |

   **Audit of the one literal that remains — `"by P{}"`:** braces **balanced** (`{` then `}`); no
   `(`, `)`, `[`, `]`; no `,`; no `;`. (Round 2 re-read all four destinations in place —
   `scenario.rs:4576-4584`, `render/game.rs:153-161`, `game_decision.rs:172-181`,
   `manabrew-compat/src/lib.rs:3590-3606` — and confirmed it is the only literal in any window;
   **labelled borrowed for the exhaustiveness, re-read by me for the literal itself.**) It satisfies
   the restated constraint, so the COMPLETE verdict at the scenario destination rests on an **audited
   property of a named literal** rather than on incidental balance. **Why the literal is not
   eliminated:** `format!` requires a literal format string, so removing it would mean either a
   per-destination helper fn or `["by P", &seat.0.to_string()].concat()` (non-idiomatic, and it
   obscures the byte-identity argument V-C1-* and A4 rest on).
4. **It keeps the reader needle in its crate root** — §5.1's per-root reach-guard. **This is A2's
   territory, labelled and retractable**; if A2 returns green it is withdrawn and the rule stands on
   the other four.
5. **It keeps the term-3 tag in its window.** The arm's tag lookup is
   `by_end.get(&ln).filter(trailing).or_else(|| by_end.get(&ln-1).filter(!trailing))` (verified at
   census `:1328-1330`) — the tag must **end on the line directly above the reader line.** Hoisting
   moves the reader line, so **the tag moves with it**; stated as an executable step.

**The rule's support, counted honestly — FOUR propositions, and L12's caveat carried.** Constraints
**1, 2, 3-restated and 5** — **four** — with constraint **4** retractable on A2. Round 2 verified
that four is the right count and that the revision-1 brief's "three" was wrong (it assumed
constraint 3 would be dropped; it was restated instead). **L12 DECLINED ON MEASUREMENT as to the
count, with its caveat stated here at the point of use:**

> **Four counts distinct PROPOSITIONS; the INDEPENDENCE of their support is weaker than "four"
> implies.** §4.3.3 itself says constraints 1 and 3-restated *"now share one derivation instead of
> making two unrelated claims"* — both descend from `chained_tail_within`'s `let mut depth = 1i32`.
> **The ledger, with every proposition PLACED against its support** (round 3's note: revision 2's
> version named three measurements and left constraint **2** unplaced, although its support is
> measured in the body two paragraphs above):
>
> | proposition | its support | measured where |
> |---|---|---|
> | **1** — the `let`'s `;` bounds the window, COMPLETE by construction | the `;` is **compiler-mandatory**, **plus** the depth-1 initialization (at depth 0 the census's own comment at `:3056-3060` says *"the tail is empty at every site"*) | `expression_end` `:2916-2930`; `chained_tail_within` `:3047-3080` |
> | **2** — the window stays free of neighbours | the **live** `.unwrap_or_default()` three lines below the manabrew destination — a verbatim `FORBIDDEN` token that a missed boundary would drag in | `manabrew-compat/src/lib.rs:3603-3605`, read in place (§4.3.3 constraint 2) |
> | **3-restated** — no `,`/`;` inside a literal can forge a boundary | the **depth-1 derivation** (every arm interior sits at depth ≥ 1) | `chained_tail_within` `:3047-3080`, `let mut depth = 1i32` |
> | **5** — the term-3 tag stays in its window | the tag-window lookup rule (tag must END on the line directly above the reader line) | census `:1328-1330` |
>
> So the rule has four propositions resting on **four** measurements, of which **one — the depth-1
> derivation — carries two**. **If the depth-1 derivation falls, TWO of the four fall together**
> (1 and 3), and that is the honest statement of the rule's fragility and the reason §5.2's probe
> targets exactly that derivation at the destination that motivated it. **The placement also bounds
> the fragility, which is the half revision 2's ledger left unsaid: constraints 2 and 5 rest on
> measurements INDEPENDENT of depth-1, so a depth-1 falsification leaves TWO propositions standing
> (2 and 5).** **The two failure scenarios are different and are not to be merged:** a **depth-1
> falsification** (A1's truncation-class red) takes 1 and 3 together and leaves **two**; a
> **reviewer's rejection of the restatement** leaves 1, 2 and 5 and therefore **three**, which is the
> fallback count stated below and is unchanged by this fold-in.

If a round-4 reviewer rejects the restatement, the rule falls back to **three** (1, 2, 5), the
spellings do not change, and the scenario destination's COMPLETE verdict becomes an unaudited
fail-open exposure that §5.2's **amended** probe measures directly.

#### 4.3.4 The spellings and their warrants

| destination | present arm (byte-identical) | absent spelling | warrant |
|---|---|---|---|
| `manabrew-compat` `StackObjectDto.controller_id` | `encode_player_id(seat)` → `"player-<n>"` | **`ABSENT_CONTROLLER_ID` = `""`** | **B-C, re-measured:** the sibling `owner_id` initializer in the *same struct literal*, under the in-code comment *"A source outside the viewer's state leaves it empty, which is upstream's own default for the field."* The **value** transfers; `.unwrap_or_default()`'s **spelling** does not (§3.3) |
| `scenario.rs` scenario render | `format!("by P{}", seat.0)` | **`ABSENT_CONTROLLER_LABEL` = `"no controller"`** (the whole parenthetical, not the digit slot) | test-facing snapshot vocabulary. Substituting only the digit would render `"Bolt (by P)"`, which *asserts a by-relationship that does not exist* and reads as a truncation bug. Term 3's requirement is to **SHOW absence**, a property of the claim the string makes |
| `phase-llm/src/render/game.rs` `seat_label` call site | `seat_label(seat, viewer)` | **`ABSENT_CONTROLLER_LABEL`** — the *same constant* | the signature does **not** widen (Note 1's universal at **11**), so the `Option` is consumed at the call site. `seat_label`'s image, read from its body at `:86-92`, is `{"You"} ∪ {"Player 0".."Player 255"}`; `"no controller"` is in neither |
| `phase-llm/src/game_decision.rs` fingerprint `:ctrl=` | `seat.0.to_string()` | **`ABSENT_CONTROLLER_FINGERPRINT` = `"none"`** | **the deliberate non-uniformity, and the reason is the register:** the fingerprint is a `:`-delimited machine memo **value**, not a human render. A spelling containing a space is wrong register for a delimited key, and `""` — though it satisfies D-ABSENT-PROPERTY by emptiness — would render `":ctrl="`, an *empty field*, the shape most likely to collide if the format gains or loses a `:`-delimited field. `"none"` is non-empty, non-digit, space-free and `:`-free — **and those last two are ASSERTED of the constant** (§6.10) |

**That these four spellings are DELIBERATELY NON-UNIFORM is the reason the vocabulary is U4 and not
part of U1** (§6.2): each is warranted by its own destination's schema or register, two of them run
in *opposite* directions on the same axis (`""` by emptiness vs `"none"` by a character witness), and
no destination's **type** determines any of them.

**D-ABSENT-PROPERTY discharged as a PROPERTY, not a fixture pair, and asserted of the production
constants.** `PlayerId` is `#[serde(transparent)] pub struct PlayerId(pub u8)`
(`phase-ast/src/types/player.rs:31`). Both universally-quantified constraints — `scenario.rs`'s
*"distinguishable from every seat spelling"* and `game_decision.rs`'s *"must not collide with any
present spelling"* — are discharged by:

> **the absent spelling is not an element of `u8::to_string()`'s image** (exactly the decimal
> strings `"0"`–`"255"`), **witnessed, for a candidate containing a character that is not an ASCII
> digit, by that character** — checkable as `chars().any(|c| !c.is_ascii_digit())` **applied to the
> production constant**.

`"no controller"` and `"none"` each carry non-digit characters, so each is witnessed a non-member
over all 256 without enumerating any. The non-digit character is a **sufficient witness, not a
necessary condition**: `""` satisfies the property **by emptiness** (every member has length ≥ 1),
which is why `ABSENT_CONTROLLER_ID` is consistent with it rather than in tension. A paired positive
is still required but it is a **reach guard, not the proof**: a present controller on the same board
renders its digits.

**The property's TRUE EXTENT, stated rather than implied — and NARROWED again per L10.** The
assertion reds on a spelling that becomes a digit string (e.g. a "fix" to `"0"`), and on a
fingerprint token that acquires a space or a `':'`. It does **not** red on `"no controller"` →
`"P0"`, because `"P0"` genuinely satisfies the property (`"P0".chars().any(|c| !c.is_ascii_digit())`
is `true`). **And it does not red if a render stops consuming the constant at all**: the two engine
constants are `pub`, so no dead-code diagnostic fires on them (`ABSENT_CONTROLLER_ID` is
file-private, so an unused-const warning **does** catch it there — and §7 step 9's **new clippy leg**
is what runs that warning). The spellings' **identity** is carried by the constants' own doc comments
plus the structural sharing of `ABSENT_CONTROLLER_LABEL`, not by a transcription in a test; the
**consumption** is `DEFERRED(phase 3-ii)`.

**Byte-identity of the present arm at both LLM destinations (V-T3-LLM's subject).** `format!("{}",
c.0)` and `format!("{}", c.0.to_string())` emit the same bytes for a `u8` — `ToString` is
blanket-implemented through `Display`. So **no `LlmDecisionMemory` value moves.** The hazard chain,
traced: `information_fingerprint` (`game_decision.rs:120`) pushes the `stack:…:ctrl=…` part into
`parts` → `fingerprint_of` (`phase-llm/src/fingerprint.rs:17`) →
`LlmDecisionMemory.last_pass_information: HashMap<PlayerId, String>` (`:237`) →
`standing_pass_available` (`:268`) ends `last_fp == &current_fp`, granting a pass **without
consulting the model** on fingerprint equality. The fingerprint is the memo's **value**; the map key
is `PlayerId`. Round 1 checked this chain hardest and confirmed it, `"none"` included.

### 4.4 The fifth decision — `UnknownController`'s rendered payload

`UnknownController`'s payload is a declared type **and** its `#[error]` template renders it, so it is
in **both** of M-C's classes. The decision is made by the site's own tag and needs no invention:
`stack.rs:450-455` requires *"a DIAGNOSTIC that must SHOW absence rather than decide with it — it
reports WHICH seat the replay could not seat, so inventing one misreports the unknown player."*
**3-i adopts the derived `{0:?}` render and states that it did.** After the widening the diagnostic
reads `Some(PlayerId(99))` on the present arm and `None` on the absent one; `{0:?}` **satisfies the
requirement on both arms.**

**No serde boundary is crossed, measured:** `ResolvedStackPushReplayInvariantError` derives exactly
`Debug, Clone, PartialEq, Eq, thiserror::Error` (`:1394`) — **no `Serialize`, no `Deserialize`** —
and the mirror sweep exits 1. **No wire, mirror or decode consequence of any kind.** *(This is also
why this destination is U1's and not U2's or U3's: there is no absence **shape** decision to make,
because there is no serde surface.)*

**And no absence spelling is owed here**, which is why this destination needs no `match`: the payload
*is* the `Option`, so `command.entry.by_default_controller()` is passed straight through. Measured
window: the new reader line's tail is `),` → depth 1, `)` → 0, `,` at 0 → boundary **on the reader's
own line.** COMPLETE, no `FORBIDDEN` token, no literal.

### 4.5 M9's carried §(c) item — ANSWERED by measurement; the charter's offered reading is INCOMPLETE

§9/M9 obliges this plan to say whether the projection collapse's deletion of
`derived_views.rs:2801-2823` **closes** the carried §(c) item or **relocates** it, and *"must not
consume it in silence."* The charter offers a reading, labelled *"offered not imposed"* (`:1596`,
verbatim): the deletion closes it, *"because the protection the item wanted was against a prose key
going stale and a deleted prose key cannot [go stale]."*

**Measured, that reading is wrong, and the direction is inverted — because the prose key is not in
`derived_views.rs`.** Asked directly:

```sh
git grep -n "derived_views.rs:" -- crates client
#   → EXACTLY ONE hit: stack_entry_controller_classification_census.rs:441
```

Read at census `:441-446`, verbatim: the module doc's **LINE-GRANULARITY NARROWING**, whose witness
is *"`engine/src/game/derived_views.rs:2804` is `controller: match
announcement_window_controller(state, entry) {`, a reader-key member sitting ON a field-init line."*

So §(c)'s *"prose-keyed unprotected site **in** `derived_views.rs`"* means **the site is in
`derived_views.rs`; the key is in the census.** 3-i deletes the **referent**, not the key. **The
deletion does not close the item — it is precisely the event that falsifies it**, on both halves: the
line coordinate `:2804`, and the transcribed fragment, which the collapse rewrites to
`controller: announcement_window_controller(state, entry),`.

**And it is UNARMED, so it goes stale silently.** `every_line_keyed_coordinate_still_matches_its_reason`
walks only `line_keyed_entries()`: `WRITER_KEY_TYPED_EXEMPT` (one entry, `replacement.rs:8509`),
`READER_KEY_SELF_REFERENCE_EXEMPT` (one entry, `triggers.rs:796`), `BUCKET_A_DECLARED = &[]`. **A
module-doc `//!` prose coordinate is in none of them.** This is §(f)'s asymmetry exactly, and
§(g)(3)'s own negative case: the 36th anchor, the one that *"resolves and byte-matches its
quotation"*. **3-i is the phase that breaks the match.**

> **MY ANSWER: the item is RELOCATED, not closed, and the relocation is an edit to census
> `:441-446` — which adds no scope path (the census is test-excluded).**

**The repair is E7's mandated one — and E7 carries USER authority (§0.1), so this is not a latitude
I am exercising but a rule I am applying.** E7's discriminator puts this fragment in scope (a
backticked expression offered as the text of a real site, under an `is` copula; and E7's rule of
thumb — *would a mechanical substitution be correct?* — answers yes). E7's repair clause: *"A
falsified transcription is repaired by restating it as a concept, never by substituting the new
spelling. Substitution resets the clock."* So the edit drops **both** the line coordinate and the
quotation and names the site by enclosing symbol plus the property that makes it an example.

**The example's substance SURVIVES the collapse**, which is what makes this a reformulation rather
than a replacement: the collapsed line `controller: announcement_window_controller(state, entry),`
is **still** a dotless reader needle sharing a line with a field-init, so the line-granularity
narrowing is still true and still has this very site as its witness.

**The clippy MEASUREMENT inside the deleted block is relocated, not deleted** (M9's device).
Measured: the general fact is **already independently preserved** at census `:2479-2486`
(`has_identity_map_arm`'s rustdoc). What is **not** preserved elsewhere is the *site-specific*
consequence at `derived_views.rs:2817-2822` — read in place in revision 2: *"MEASURED under
`clippy-driver -D warnings`: the `map_or_else` identity form is REJECTED
(`clippy::unnecessary_option_map_or_else`) and the lint's own `help:` suggests `unwrap_or_else` — the
one spelling the vocabulary forbids by name. The compiler-blessed 'fix' is therefore a vocabulary
violation, and the explicit match is the only form that is both admissible and green."*
**Relocation target, named and reasoned:** `announcement_window_controller`'s surviving
`CTRL read 6` comment block (`derived_views.rs:2858-2864`) — because `:2865`'s
`.map_or_else(|| …, |obj| Some(obj.controller))` is **the surviving `map_or_else` in that file** and
is therefore the one a future editor would be tempted to "fix".

> **Noted for MG5's benefit, because the two touch the same sentence:** this measurement covers the
> hoisted arms' **SHAPE** and nothing else. It is not a clippy *run*, and it says nothing about the
> lint classes a rewrite across nine production files introduces. That is why §7 step 9 now carries
> a clippy leg of its own.

---

## §5. STEP 3.5 — PROBES: WHAT I MEASURED, WHAT I DERIVED, WHAT I ASKED FOR

### 5.1 **MEASURED: the per-root reader-key reach-guard — carried, reproduced by round 1, N7 repaired**

`every_population_member_carries_a_classification` carries **per-root floors**, read from its body
(`:1895-1912`), with the arm's own comment *"the two single-file roots contribute exactly one member
each, so no aggregate member floor can witness either"* and the failure text *"reach-guard: root
{root} contributed {found} reader-key members (< {member_floor}) — the key stopped seeing this
crate."*

| root | file floor | **reader-key member floor** |
|---|---|---|
| `engine/src` | 400 | 15 |
| `phase-ai/src` | 100 | 5 |
| **`manabrew-compat/src`** | 1 | **1** |
| **`phase-llm/src`** | 5 | **1** |

Measured occupancy of **all five** `READER_NEEDLES` per root at `ce362596` — the 24-cell table round
1 reproduced **cell for cell, file counts included**:

| root | `.by_default_controller(` | `.controller_for_unwidened_representation(` | `stack_object_controller(` | `announcement_window_controller(` | `targeting_source_controller(` | `.rs` files |
|---|---|---|---|---|---|---|
| `engine/src` | 76 | 6 | 12 | 2 | 4 | 466 |
| `phase-ai/src` | 45 | 0 | 2 | 0 | 0 | 236 |
| **`manabrew-compat/src`** | **0** | **1** | 0 | 0 | 0 | **1** |
| **`phase-llm/src`** | **0** | **2** | 0 | 0 | 0 | 18 |

> **CONSEQUENCE: 3-i deletes `.controller_for_unwidened_representation(` from `READER_NEEDLES`
> (V-DEST (b), warranted by M-A as an orphan key). The moment that needle goes,
> `manabrew-compat/src` and `phase-llm/src` BOTH fall to ZERO reader-key members and
> `every_population_member_carries_a_classification` reds twice — UNLESS each of those three
> destinations' replacement spelling places a SURVIVING needle (`.by_default_controller()`) on a
> line inside its own root, carrying a classification tag in its window.**

This converts three of the four rendered-absence spelling decisions' **placement** from free choices
into **constrained** ones, and it is constraint 4 of §4.3.3. It is a plausible member of the "4
census arms" the seam probe redded (charter §3; the edit set was reverted, so irreproducible) —
**offered as a candidate explanation, not as an identification.** **It adds no scope path**: all
three files are already in the nine, and the census is test-excluded.

**N7 — the tag-preservation corollary, with its warrant stated INDEPENDENTLY of A2.**
3-i may **not** delete the term-3 tags at `render/game.rs:157`, `game_decision.rs:176` or
`manabrew:3593`. **Warrant, read at census `:1868-1881`:** after the `Key::DefMod` branch's own
`continue`, the arm reaches

```rust
if m.tag.is_none() {
    unclassified.push(format!("{}:{} [{:?}] — no tag in window", m.file, m.line, m.key));
}
```

— which reds for **every** key whose member carries no tag in its window, **independently of the
per-root floors.** So the corollary follows from the untagged-member arm, not from §5.1's
reach-guard. **Round 2 verified this independently** (it re-read the arm and confirmed the
`m.tag.is_none()` check is textually before and wholly independent of the per-root floors).

> **STATED FOR THE EXECUTOR: if A2 returns green and constraint 4 is retracted per §10, the
> tag-preservation corollary is NOT retracted with it.** The two have different warrants in the same
> function, and only the first depends on A2.

### 5.2 **DERIVED IN FULL, AND PROBE REQUESTED — §5.5's open limit (the truncation class)**

The charter carries an existence proof that a green, non-evasive spelling exists, and states its
limit: *"sound on the `FORBIDDEN`-token class and **unproven on the arm's second failure class**, the
truncation case where the scan cannot locate the `match`'s expression boundary."* That arm is
fail-**closed**: it reds both on a forbidden token and when it cannot see the chain's end.

**Functions read in full:** `expression_end`, `chained_tail_within`, `reader_chained_tail`,
`forbidden_totaling`, `enclosing_fn_body_end_in`, `ChainTail`, `ChainTailLimit`, the arm's own body,
and `code`/`code_span` in `crates/engine/src/source_census.rs`.

Traced against §4.3's hoisted `let` at the **manabrew** destination, char by char:

```
reader line   let controller_id = match entry.by_default_controller() {
              half[reader_end..] == ") {"   (depth starts at 1 — chained_tail_within:3059)
              1 -> ')' -> 0  (0 < 0 false, continue) -> '{' -> 1 ; end of seg -> None
walk  +1      Some(seat) => encode_player_id(seat),
              1 -> '('2 ')'1 ; ',' at depth 1 -> NOT a boundary -> None
walk  +2      // DEFERRED(phase 3-ii): ...     -> code() truncates at '//' -> no chars
walk  +3      None => ABSENT_CONTROLLER_ID.to_string(),
              1 -> '('2 ')'1 ; ',' at depth 1 -> NOT a boundary -> None
walk  +4      };
              1 -> '}' -> 0 ; ';' at depth 0 -> Some(at)   <-- BOUNDARY FOUND, limit == None
forbidden_totaling(half, tail, warrant)
    scanned carries no ".unwrap_or(", ".unwrap_or_default(", ".unwrap_or_else(",
    ".map_or(", ".map_or_else(", ".expect(", ".unwrap()"      => None. GREEN ON BOTH CLASSES.
```

**So the derivation says the truncation class does not arise, and the reason is structural rather
than incidental: a `let` statement's terminating `;` is compiler-mandatory, so `expression_end` is
guaranteed a depth-0 boundary inside the enclosing `fn` body.** The bound is available:
`enclosing_fn_body_end_in` searches backward for the nearest `fn <ident>` line (closures use
`|args|`, not `fn `) and forward to the first `opened && depth <= 0`; every one of 3-i's
destinations sits inside a named `fn` with code after the match.

**THIS IS A READING OF A HAND-TRACED CHARACTER WALK, AND I AM NOT PROMOTING IT.**

#### The probe spec, restated — and **nothing it measures has changed in revision 2**

> **THE PROBE IS ACCEPTED AND STILL QUEUED** (cargo lock held by peer sessions; the orchestrator owns
> acquisition). Its spec was written against **revision 1 §5.2**, and it has already been amended
> twice — once for scope, once for the candidate spelling — with the queue being the only thing that
> stopped it measuring something the plan no longer prescribed. **So revision 2 states explicitly:
> the SPELLING VOCABULARY is unchanged, the HOIST SHAPE is unchanged, and BOTH DESTINATIONS are
> unchanged. The spec below is identical in substance to revision 1's and is restated only so the
> comparison is on the page rather than in a diff.**
>
> The candidate is **two** hoisted `let`s:
>
> 1. `crates/manabrew-compat/src/lib.rs` — `let controller_id = match entry.by_default_controller()
>    { Some(seat) => encode_player_id(seat), None => ABSENT_CONTROLLER_ID.to_string() };` placed
>    **above** the `StackObjectDto {` literal (so `owner_id`'s live `.unwrap_or_default()` stays out
>    of the window — constraint 2's hostile).
> 2. `crates/engine/src/game/scenario.rs` — `let controller_phrase = match
>    entry.by_default_controller() { Some(seat) => format!("by P{}", seat.0), None =>
>    ABSENT_CONTROLLER_LABEL.to_string() };` placed **above** the `StackSnapshot {` literal. **This is
>    the destination whose window carries `"by P{}"`, i.e. the one MG3-of-round-1 is about, and the
>    scenario leg is the amendment that must not be lost.**
>
> Read **both** failure classes from the arm's own failure text: *"`<tok>` CHAINED AFTER a reader
> call"* = token class; an unscannable-chain message = truncation class.

**Assertion 1 (A1) — `no_reader_line_totals_the_option_into_a_seat` PASSES against the candidate at
BOTH destinations.** *If it comes back the other way:* a **token-class** red at manabrew means the
boundary was missed and `owner_id`'s `.unwrap_or_default()` was dragged in → shorten the window
further and re-probe. A **truncation-class** red at **scenario** falsifies the restated constraint 3
**at the destination that motivated it** — and per **L12**, it would falsify constraint 1 with it,
since the two share the depth-1 derivation. The response is the fallback below.

#### **MG4 REPAIRED — the scenario fallback is an EXTENSION of charter `:1175`, not a chartered route**

**Charter `:1175`, read in place by me, verbatim:**

> *"If 3-i concludes no non-evasive spelling is green, the correct route is an **additive census
> declaration** that **this destination's `""`** is a non-seat encoding — under F5's license, which
> names phase 3 — and **not** a spelling trick."*

**And the sentence's scope, measured from its position:** it sits **immediately after** the existence
proof *"an explicit `match` on the accessor with `Some(p) => encode_player_id(p)` and
`None => String::new()`"*. `encode_player_id` is **manabrew's** (`manabrew-compat/src/lib.rs:3062`).
**So *"this destination's `""`"* is the manabrew destination, and the `""` is manabrew's spelling.**
Round 2's reading verifies against my own.

**Revision 1 applied this sentence to a truncation-class red at the SCENARIO destination — whose
spelling is `ABSENT_CONTROLLER_LABEL = "no controller"`, not `""` — and called it "chartered
verbatim". That attribution is wrong, and it widened silently between its two points of use**
(§5.2 quoted it with `""` intact; §10's A1 row restated it as *"this destination's encoding"*).
**Repaired: the quotation now appears with `""` intact at BOTH points of use, and the scenario
fallback is stated as my extension, with its own argument.**

**F5's reach, measured, because the plan previously did not ask:**

```sh
grep -n 'F5' phase-charter-round-13          # -> NOTHING. F5 is not a round-13 finding.
grep -n 'F5' phase-charter-revision-5        # -> :1175, :1320, :1327, :1473, :1478, :1576, :1601, ...
```

Charter rev 5 `:1601` is F5's disposition row, read in place: F5 is **"CARRIED SETTLED WITH
MODIFICATION into 3-ii (mechanism) and 3-iii (further rows)"**, and its subject is the census's
**push-authority roster** family — `PUSH_AUTHORITY_NEEDLES`, `CONTROLLERLESS_PUSH_AUTHORITIES`,
`CONTROLLERLESS_FIXTURE_AUTHORITIES`, keyed on **file + enclosing function** with a **declared
occurrence count**, because `push_occupancy_is_undeclared` keys on the file alone.

> **ANSWER TO THE QUESTION THE PLAN SKIPPED. Does F5's license reach a `"no controller"` declaration
> at `scenario.rs`? NO — and the question is slightly mis-framed, which is itself the answer.** F5's
> license is a license to **add a declaration TO THE CENSUS**, not to declare anything at
> `scenario.rs`: the fallback's mechanism is an edit to a test-excluded file, and nothing about
> `scenario.rs` would be declared *at* `scenario.rs`. What F5 does **not** reach is the *subject*:
> F5's roster family is about **push authorities**, not about a reader-line non-seat encoding, and
> the charter settles F5 into **3-ii/3-iii**, not 3-i. The `:1175` sentence's *"under F5's license,
> which names phase 3"* is the charter asserting that the **run** may add census declarations of this
> shape; it is not a 3-i-scoped grant naming a particular roster.

**So here is the extension, as mine, with its own argument — three parts.**

1. **The act is additive and test-excluded.** The declaration lives in the census, which T2 excludes
   outright, so it moves no scope path and no T2 figure. This half is common to manabrew's case and
   scenario's and needs no extension.
2. **The subject is the SAME PROPOSITION at a different destination** — *this encoding is not a seat
   encoding* — and at the scenario destination that proposition is **already proved, more strongly
   than at manabrew**. `"no controller"` is a non-member of `u8::to_string()`'s image **by a
   character witness** (two spaces and eleven letters, none an ASCII digit); manabrew's `""` is a
   non-member **by emptiness**. A declaration of an already-proved property is a weaker act than a
   declaration of an assumed one, so the extension runs in the safe direction.
3. **The constraint the extension must respect, and it is the one that makes this an extension rather
   than a free move:** the declaration must be an **additive non-seat-encoding declaration**, and
   **must NOT be an `EXEMPT_*` entry**. Adding an exemption keyed on an enclosing fn name would
   falsify that roster's own stated identity rule (census `:789-792`, `:1325-1330`), which is
   §12-out-of-bounds — the same boundary §4.1 names for the defining-module key. The charter's own
   phrase *"and **not** a spelling trick"* is the parallel prohibition on the other side.

**If a round-3 reviewer rejects the extension**, the consequence is bounded and I state it: the
scenario destination's COMPLETE verdict stays an **unaudited fail-open exposure** pending the probe,
`A1` stays UNMEASURED, and **no §4 decision, no Verification Matrix row and no T2 figure moves** —
which is the same bounded consequence revision 1 claimed, now resting on an argument rather than on
a misattributed quotation.

**Assertion 2 (A2) — `every_population_member_carries_a_classification` PASSES for
`manabrew-compat/src` and REDS for `phase-llm/src`** under a deliberately partial candidate (needle
deleted; only the manabrew site re-pointed). **The `phase-llm/src` red is the DESIGNED POSITIVE
CONTROL** — it proves the reach-guard fires and that §5.1's finding is real rather than a reading of
the source. *If `phase-llm/src` stays green at 0 members:* **§5.1's finding is wrong and §4.3.3's
constraint 4 is retracted.** The uniform `let` rule survives on **1, 2, 3-restated and 5** (with
L12's caveat), so the spellings do not change; the plan stops asserting a spelling-**placement**
constraint for `manabrew` and `phase-llm`, and V-CENSUS-i drops its per-root reach-guard row. **The
tag-preservation corollary survives either way (§5.1/N7). No §4 decision and no T2 figure moves
either way.**

**Preserved discipline, stated because both rounds checked it:** nothing in this plan **depends** on
A1 or A2; this plan does **not** promote A2; and it **nowhere leans on the orchestrator's
reading-level verification of A2's mechanism.** Round 2 re-confirmed this by grepping every
"orchestrator" mention in revision 1 (`:6`, `:153`, `:1013`, `:1083`, `:1885`) and finding none that
leans on it — `:153` cites the orchestrator only to record that its figure of 12 was wrong. **A
verified mechanism is not a fired instrument.** The same discipline is applied in revision 2:
every "orchestrator" mention here is about lock ownership, probe queueing, or a corrected count.

### 5.3 **MEASURED: the instruments that are INSENSITIVE to 3-i, asked rather than assumed**

- **`every_line_keyed_coordinate_still_matches_its_reason` — insensitive.** `line_keyed_entries()`
  yields from exactly three constants, read in full: `WRITER_KEY_TYPED_EXEMPT` (one entry,
  `engine/src/game/replacement.rs:8509`), `READER_KEY_SELF_REFERENCE_EXEMPT` (one entry,
  `engine/src/game/triggers.rs:796`), `BUCKET_A_DECLARED` (**`&[]`**). **Zero line-keyed coordinates
  point into any of 3-i's nine paths**, so 3-i's line shifts in `game_state.rs` and
  `derived_views.rs` move nothing. Its reach-guard (`examined > 0`) is satisfied by the two
  surviving entries.
- **`caller_composed_5k_rosters_still_match_the_tree` — insensitive, with a constraint.** It counts
  `call_occurrences` of `pending_spell_resolution_snapshot(` (expected **3**) and
  `arm_on_resolution_hooks(` (expected **2**) over `engine/src/game/stack.rs` — **one of the nine.**
  **Constraint for the executor: do not add or remove a call to either symbol in `stack.rs`.**
- **`bucket_a_is_empty_of_undeclared_members` — insensitive.** `BUCKET_A_ROUTED`'s entries name only
  `phase-ai/src/tactical_gate.rs` and `phase-ai/src/planner/mod.rs`; **3-i touches neither** (both
  3-ii's). It is keyed on spelling + occupancy, not on a line.
- **No census arm asserts a term-3 tag COUNT.** Asked by sweeping every `term_3`/`Term3` reference
  (13 hits — the predicate, the per-tag composition, the arm, the plants; paired positive: the
  instrument found them). `every_term_3_tag_names_its_surface_and_why_it_must_show` walks existing
  tags only. **So deleting one of `derived_views.rs`'s two term-3 tags adds no red.**
- **`term_3_head_defects`' three token checks (`:3508-3520`):** `CTRL read 3 ` (with its trailing
  space), then `'→'`, `"SHOW absence"`, `"phase 3"`. All ten tags carry all three today. **Every
  sub-phase name contains the substring `phase 3`**, so each tense correction stays green — and
  `stack.rs` spells it `Widens in` / `phase 3` across a line break, with the token wholly on the
  second line; a tense-correcting executor must not lose it.
- **`derived_views.rs:3550-3558` and `:6277-6296` — unforced except for one literal.** `:6277` is a
  `StackEntryDisplay { … controller: PlayerId(0) }` struct literal → **forced** to
  `Some(PlayerId(0))`. `:3557` decodes a row serialized from a live projection (key present) →
  unforced. Neither test asserts `controller`.
- **`owner_printing_carriers.rs`** — zero `controller` tokens (exit 1). Unforced. Its
  `assert_transparent` serializes a row; under §4.2's branch `Some(PlayerId(n))` still emits `n`, so
  byte shape is unchanged.
- **The three new `const` declarations are census-inert, asked rather than assumed** (§4.3.1): a
  `pub const ABSENT_CONTROLLER_*` carries no `.controller` field token — no dot, no receiver — so it
  joins no defining-module-key population, and the census's own paired-negative plant already proves
  *"the bridge's own name is not a field-token access"*.

### 5.4 **BORROWED, labelled at this point of use** (§(zz.4))

- **The 3-i seam's green tree** (Entry 238 §A): `28779 passed / 6 failed / 19 ignored`, where the
  **6 = 2 known card-data + 4 census arms**; `tsc` exit 0; the destination grep; the byte-exact
  revert. The verified half is the build log, the summed accounting, the `tsc` exit and the revert;
  **that the green came from the specific destination edit set described rests on the executor's
  testimony**, and that the 4 census reds were 3 cosmetic + 1 substantive is irreproducible (the
  edits were reverted). **Not re-probed — by instruction, by revision 4, by round 4, and not by me.**
  Carried as `28779 / 6 / 19` with its `2 + 4` split **at every point of use**, per R2-F.
- **`#[serde(transparent)]` on `PlayerId` as a serde-VERSION fact.** The `transparent` consequence
  (`Some(PlayerId(n))` and `PlayerId(n)` serialize identically) is a *type* fact and is **not**
  borrowed; the serde-version provenance is.
- **The byte-identity of serde's `missing_field` across 1.0.228 and 1.0.229** (round 1's reviewer).
  The lock pins **1.0.228**. **No decision here depends on it:** the serde-derive facts route (i)
  uses are pinned by this repository's own `⚠ MEASURED` rustdoc and by a live field and its test
  (§3.4), and V-FENCE-ADMIT asserts the error on the **field name** rather than on serde's exact
  wording — **and after MG2's repair it does not rest on the field name either** (§6.10 leg (a)).
- **The census's 14 arms passing at this HEAD.** The **14** is now re-derived by me as a command
  (§1.2), and it is **stated as step 8.7's arm-level reach guard** (L11). Which arms pass at this
  HEAD remains borrowed.
- **Round 4's 21-member prose-layer bound.** I re-read the load-bearing prose occupancies myself; I
  did **not** re-run the 21-member sweep.
- **`cargo-nextest` substitution.** The charter's *"full nextest run"* is discharged by `cargo test`;
  **the substitution must be stated in the commit message, never silently made.**

#### Borrowed from round 1's review — one carried, one now SUPERSEDED by round 2 (L7)

- **SUPERSEDED, and this is exactly why labelling matters.** Revision 1 borrowed round 1's
  independent re-derivation that there is *"no production reader of `StackEntryDisplay.controller` or
  of the fence's controller outside the nine paths"*, and did **not** re-run it. Round 2 re-ran it
  with a broader instrument and found it **true in substance and FALSE AS WORDED**:
  `client/src/components/stack/StackEntry.tsx:210` **is** such a reader. **I re-read that
  coordinate myself rather than carrying round 2's report**: `:64` declares `details?:
  StackEntryDisplay`, `:210` is `const liveController = details?.controller ?? entry.controller;`,
  and the comment at `:205-209` calls the `??` *"this file's own established structural fallback for
  a prop the sole production caller always supplies … not a semantic choice between two engine
  fields."* **It is UNFORCED** (the mirror type is unchanged, `None` is unreachable at 3-i, so bytes
  and behaviour are identical) **and `StackEntry.tsx` is chartered to 3-ii by R2.** So the claim's
  *use* survives and its *wording* does not: **every statement of it in revision 2 reads "no
  FORCED reader outside the nine paths."** T2 = 9 stands and no figure moves.
  **BORROWED from round 2, not re-run by me:** the rest of round 2's broader sweep — no
  `StackResolutionEntryFence { … }` struct literal anywhere in `crates`/`client` (paired positive: 15
  files naming `StackResolutionEntryFence::`); the only Rust reads of a widened member being
  `game_state.rs:47676` and `spell_controller_is_derived.rs:2329`; `StackEntryDisplay {` literals
  only at `derived_views.rs:2778` and `:6277`; zero `controller` tokens in `StackDisplay.tsx` and
  `StackTargetArcs.tsx`.
- **CARRIED and re-confirmed by round 2 item by item:** the audit of §8 against charter §5.4
  (lines 1154-1168) as *"all 12 charter bullets present and correctly phase-attributed, nothing
  added."* Round 2 re-ran it in full and reproduced **12**, plus one charter-attributed restatement
  (§(h)/CR 608.2h). I re-read §5.4 itself; I did not re-derive the per-bullet attribution a third
  time. **Labelled borrowed from round 2.**

#### Borrowed from round 2, labelled at each point of use

| borrowing | where used | re-run by me? |
|---|---|---|
| the fence's three **fail-closed** production consumer sites (`engine.rs:1117-1130`, `engine.rs:11048-11052`, `engine_resolve_batch.rs:665-666`) | §4.1's case-against, third bullet — the `null` cost is the conservative direction | **No.** Labelled borrowed; no decision rests on it (it only *weakens* an objection I already answer) |
| the both-directions residue claim for restated constraint 3 (unbalanced closer fail-OPENS, unbalanced opener fail-CLOSES) | §4.3.3 constraint 3 | **No** for the both-directions half; **yes** for the depth-1 derivation it rests on |
| the exhaustiveness of *"`"by P{}"` is the only literal in any window"* across all four destinations | §4.3.3's table | **No** for the four-destination sweep; **yes** for `"by P{}"`'s own balance audit |
| the `StackEntry.tsx:210` counterexample | §5.4, §6.2, §10 | **YES — re-read in place** |
| `format.rs`'s `deserialize_with`-under-`remote` art | §3.5, §4.1 ground 3, §10 A6 | **YES — re-read in place, with its own coordinates** |
| charter `:1175`'s scope (the manabrew position) | §5.2's MG4 repair | **YES — re-read in place** |
| CR 400.7's text and its entry-locality use in the fence's rustdoc | §4.1 ground 7, §6.11 | **YES — re-verified as number + sentence** |
| `phase-llm`'s dev-deps carrying `test-support`, so step 9 leg 2 is self-sufficient | §7 step 9 | **YES — re-read `crates/phase-llm/Cargo.toml`** |
| all seven of CR 109.4's lettered sub-rules each **assigning** a controller | §6.11's disclosure | **No.** Revision 1 read all seven and round 2 re-read all seven; I did not read them a third time, and nothing turns on it — 109.4 is cited nowhere in my prescriptions |

### 5.5 **NOT MEASURED AND NOT KNOWABLE WITHOUT A BUILD — each named and left unrun**

I claimed no cargo lock and ran **zero** compiling cargo commands.

| probe | why it matters | disposition |
|---|---|---|
| restricted `cargo test -p phase-engine --no-fail-fast` on the census target against §4.3's **two-destination** candidate | **settles A1 and A2** | **REQUESTED; accepted and queued by the orchestrator. Spec RESTATED in §5.2 and UNCHANGED in substance** — spelling vocabulary, hoist shape and both destinations are identical to revision 1's. Both assertions labelled UNMEASURED with their contingencies |
| a forged fence payload with `controller` **deleted**, decoded; and one with `"controller": null`, decoded | **V-FENCE-ADMIT's own legs** | **3-i's gate.** Not a plan-acceptance input: the admission change is derivable from the struct body, the delegating `Deserialize`, the field attribute and `:10897-10922`'s in-repo `⚠ MEASURED` record, all read. **No longer A6's settler** — A6 is settled by reading (§3.5) |
| `cargo clippy -p phase-engine -p phase-llm -p manabrew-compat --all-targets -- -D warnings` | **MG5's leg.** Which lint classes actually fire is build-settled | **3-i's gate, NEW in revision 2.** The gap is in the verification plan regardless of which class fires, which is why the leg is added rather than the prediction |
| `pnpm --dir client run type-check` after the nine paths land | **no cargo lock, no Rust build** — cheapest decision-bearing probe this run has. **Confirms rather than discovers** | **3-i's gate** |
| `size_of::<StackEntry>()` pair | claim 6 | **`DEFERRED(phase 3-ii)`**. `StackEntry` is untouched |
| the nine-cell M1–M3 per-key census sharpness procedure | charter `:2658-2660` | **`DEFERRED(phase 3-ii)` / `(phase 3-iii)`** |
| `cargo engine-inventory` | `/add-engine-variant`'s paper trail | **no subject on 3-i** (§2). `data/engine-inventory.json` is gitignored — a stated cannot-answer |

**Standing cannot-answers, each "I could not find out" and never "your code is broken":** **Tilt is
NOT running** here and must not be installed (detect: `tilt get uiresource clippy >/dev/null 2>&1`;
exit 0 = up); **`cargo-nextest` is NOT installed**; **`cargo check --workspace --all-targets` CANNOT
run on this box at any commit** — `crates/feed-scraper` takes default-featured `reqwest` →
`native-tls` → `openssl-sys`, whose build script fails for want of `libssl-dev`, exiting **101 with
zero rustc diagnostics**; **`--exclude feed-scraper` is required** on any workspace-wide command.

**Instrument hazards carried into every command in this plan:** plain `cargo test -p phase-engine`
**fail-fasts** after `--lib` and surfaces only one of the two known pre-existing failures —
**`--no-fail-fast` is required**; the second
(`giada_metallic_mimic::entry_projection_coverage_over_the_export`) lives in `shard_3`. Both stem
from a **stale `client/public/card-data.json`**, which is **not regenerated** (it needs the lock and
would rewrite a ~99 MB artifact other sessions read; it is gitignored, so regenerating produces no
git diff — the reason not to touch it is cost and contention, not tree cleanliness). **`grep` here is
ugrep 7.8.4**: it reads nothing and exits 1 silently if stdout is the file it reads, so no summary
here was redirected into a file it scanned, and **every pattern is anchored.** **`wc -l` is used for
every line count.** **A broad grep is a different instrument from a narrow one and cannot refute it**
(§1.3's worked example). **A histogram cannot report a zero** — absences are asked directly, each
with a paired positive. **A figure assembled from per-class counts can double-count** — CMD-16's 16
is asked as a total and reconciled against V-DEST (a)'s 12 + the census's 4.

---

## §6. STEP 4 — THE MANDATORY ARCHITECTURAL SECTIONS

### 6.1 Pattern Coverage

**Class: every representation destination of the by-default controller.** Not one card, not one
destination — the **seven** destinations the bridge serves, adjudicated as a class by the mechanism
that produced them (the compiler enumerates them; CMD-16 regenerates the count).

**Cards covered by 3-i alone: ZERO, and that is correct by construction.** Phase-plan mode assesses
the *"if the answer is 1, stop"* gate against the **charter's class attribution**, not this phase's
diff. 3-i is an infrastructure sub-phase of a type-widening run whose class is *"a controllerless
stack object"* — the engine's combat-damage stack entry, which per **CR 109.1** is not a CR object at
all and per **CR 510.1** models a turn-based action that *"doesn't use the stack"* (§6.11). No card's
behaviour changes here and none is meant to. **The general pattern is already built and 3-i is its
completion, not a special case** (§3.1).

**What makes this a building block rather than seven edits:** after 3-i, *"a destination that cannot
answer 'who controls it' says so"* is expressible at every representation surface in the workspace —
Rust field, foreign protocol encode, human render, machine memo key, diagnostic payload, TS mirror —
in **one named absence vocabulary** (§4.3.1, which 3-ii's behavioural assertions import rather than
re-transcribe) with **one structural spelling rule** (§4.3.2) and **one decode-admission posture**
(§4.1). The next destination added anywhere inherits all three.

### 6.2 Sizing (MANDATORY — the measured input to per-phase T2 re-adjudication) — **ROUND 2's BLOCKING FINDING REPAIRED; ROUND 3's TWO MATERIAL FINDINGS (M1, M2) REPAIRED HERE**

> **Reader's map for round 4.** This is the only section round 3 faulted, and both of its findings
> are in this section's **warrant** and its **criteria application**, not in its figures. **Unchanged
> and re-measured by round 3: T1's consequences, the four units' contents, all 15 rows, every row
> attribution, the dependency edges, T2 = 9, margin 4, and the FAILS verdict.** **Changed in
> revision 3:** the T1 warrant (now a disclosed **departure** on a clause-falsification ground,
> M1 — see the sub-section below the routes discussion), the unit **anchor** (now attributed and
> **used as the test**, M2), and **criterion 3** (now read **once**, M2).

#### What was wrong, and which of the two offered routes revision 2 takes

Round 1's B2 found the *"(γ) adds no unit"* sentence contradicting §4.1's own ground. Revision 1
repaired that half — the sentence is deleted, (γ) became U2, all 14 rows were attributed, the
bookkeeping closed, and round 2 confirmed each of those. **⚠ CORRECTION (M1, §0.6): revisions 0, 1
and 2 all treated that sentence as revision 0's own prose — revision 2 attributes it to
*"revision 0's"* §6.2 at this very line. IT IS THE FROZEN CHARTER'S**, at **`:1259-1261`, inside §5,
3-i's own section**; revision 0 reproduced the charter's paragraph near-verbatim and without
quotation marks, and the mislabel was inherited twice. It is quoted as the charter's below, and the
departure from it is disclosed as a departure. **Round 2 then found the identical contradiction ONE
LAYER UP:** U1's warrant was stated as explicitly **type-scoped** — *"each one's
type **is** the accessor's return type"*, *"the one-unit reading holds for the nine **type**
destinations"* — while U1's own registration-surface column contained two things that are **not
types**: D-ABSENT-VOCAB's three constants and their four rendered destinations, and D-SERDE-SHAPE.
And all five of revision 1's **own** U2 criteria applied to the rendered-absence vocabulary, the
second most sharply, since §4.3.4 argues at length that the four spellings are **deliberately
non-uniform**.

**The escape route is closed, and I verified the closure by reading rather than carrying it.** Round
13 `:3051-3053`, read in place: *"the read rewrites are that mechanic's call sites; the **vocabulary
is that mechanic's API surface**, not a second mechanic — it is **the set of narrowings the
accessor's return type admits**, and it cannot exist apart from the accessor."* Charter rev 5
**`:1491-1493`, inside §7 (phase 3-iii)**, quotes the same sentence — cited here for the
**quotation**, which is round 13's and phase-neutral, and not for anything §7 decides about
3-iii's unit count (§0.2). **That is a TYPE-LEVEL narrowing vocabulary** — the set of
shapes `Option<PlayerId>` admits — **not the rendered absence spellings chosen per destination.**
Revision 1 never claimed round 13 covered the spellings, and it could not.

**The brief offers two routes: widen U1's warrant with a reason that does not contradict U2's
criteria, or make the non-type decisions their own units. I take the SECOND, for a stated reason:**
the first is not available. U2's criterion 1 is literally *"it is not a type"* and criterion 2 is the
opposite-directions argument, which applies **more** sharply to the vocabulary than to the fence
(§4.3.4). Any widening of U1's warrant broad enough to swallow a non-type decision contradicts the
criteria that justify U2's existence — i.e. it would repair the inconsistency by **relocating** it,
which §0.5's own standard forbids. **So U1's warrant stays exactly as narrow as round 2 found it
sound, and the non-type decisions leave U1.**

#### T1 = 4 EXCEEDS 3-i's CHARTERED BAND. It is a DEPARTURE, and here is the warrant — M1 REPAIRED

**Revision 2 claimed T1 = 4 was "inside the charter's own stated range." That claim was FALSE, and
it was false in the most specific way available: the band it quoted belongs to a DIFFERENT PHASE.**
Three facts, each re-derived by me from scratch against §0.2's section map:

1. **The sentence revision 2 cited is PHASE 3-iii's.** *"T1 = 1 under the charter's unit definition,
   **up to 7** under the strictest possible reading"* is at **`:1489`, inside §7 (1388-1501) = phase
   3-iii**. Revision 2 cited it as `:1490-1492` — the *following* sentence plus the round-13
   vocabulary quotation — and that adjacency is the error mechanism, since §6.2's earlier paragraph
   legitimately cites the round-13 quote 14 lines later in the same charter section.
2. **3-i's own band is `:1252`, inside §5 (722-1266) = MY phase**, and it reads:

   > ***"T1 = 1 under the charter's unit definition, 2 under the strictest alternative reading."***

   **So 3-i's chartered band is 1 or 2, and T1 = 4 EXCEEDS IT.** Revision 2 stated this band
   **nowhere** (`grep -c 'alternative reading'` over revision 2 → **0**, exit 1); revision 0 stated
   it correctly at its own `:865` and the statement was lost in revision 1.
3. **The same §5 paragraph ends with a frozen-charter clause DIRECTLY OPPOSED TO U3**, at
   **`:1259-1261`, inside §5**, quoted here as the charter's:

   > ***"D-FENCE-ADMIT adds no unit: it is the same mechanic's third destination declaring absence,
   > and it is the decision the other two already carry."***

   U3 **is** D-FENCE-ADMIT reported as a unit. **This plan departs from that clause, and says so.**

**THE WARRANT, which is stronger than the one it replaces: falsifying the clause removes revision
5's ground for carrying the inherited band forward** (MECHANISM CORRECTED IN REVISION 4 — M3,
§0.7; revision 3's version was chronologically impossible). **`:1252`'s band sentence is INHERITED,
not computed over revision 5's decision set:** it is byte-identical to
`phase-charter-revision-4:907` — `sed -n '907p' phase-charter-revision-4 | md5sum` and
`sed -n '1252p' phase-charter-revision-5 | md5sum` both give `b34286b1c23c123ef7790e88e062e339` —
and it was authored when `grep -c 'FENCE-ADMIT'` returned **0** over revision 4, round 13,
`phase-charter-revision-1-round-3` and the errata, against **37** over revision 5 alone. **So
`:1259-1261` is not the band's premise.** It is what revision 5 **appended** after that carried
paragraph's final full stop, and its function is to warrant **carrying the inherited band forward
unchanged over a newly added, independently branchable decision row**. **Rounds 1 and 2 falsified
that clause by measurement, and this plan carries both measurements:**

- **Round 1's B2 (blocking), confirmed by round 2:** the *"adds no unit"* sentence **contradicts
  §4.1's own ground**. §4.1 ground 4 measures that the absence axis is **forced in OPPOSITE
  DIRECTIONS** at the two serde surfaces — the display field must **not** emit `null` (its TS mirror
  is `PlayerId | undefined` under `"strict": true`), the fence **must** emit `null` (it is the
  discriminator the frozen 3-ii row V-RT3 needs) — and the fence has **no mirror at all** (mirror
  sweep → exit 1). **An axis forced in opposite directions at two destinations by two measured facts
  is not "the decision the other two already carry."** That is revision 5's appended clause, measured false.
- **Round 2's B1 (blocking):** a decode **admission** is **not a type**, so it does not fall under
  U1's type-scoped lockstep warrant — which is the *other* half of the charter clause's reasoning
  (*"the same mechanic's third destination"* is a type-destination argument).

**So the departure is not a preference and it is not silent: revision 5's ground for carrying its
band forward over D-FENCE-ADMIT rests on a clause two review rounds measured false, so the band is
not re-derivable over revision 5's own decision set — therefore `:1252` does not foreclose T1 > 2.** Nothing in this plan
asks that `:1259-1261` be edited or reversed — the charter is frozen and this plan does not touch
it. The orchestrator has separately surfaced to the user the question of whether an **errata** entry
should record `:1259-1261` as falsified. **That is not mine to decide and nothing here depends on it:
this plan reads the same either way**, because the disclosure above is what a departure requires
whether or not an errata entry later records it.

**And the departure cannot move the gate, measured.** **T2 = 9 < 13, so the conjunction FAILS at
every T1 — 1, 2, 4 or 7** (derived independently four times in this loop, the fourth by round 3).
A unit-count argument cannot re-fire a gate whose binding constraint is T2. **What the departure
costs is therefore disclosure, not correctness — which is exactly why it must be disclosed rather
than dressed as a consequence** (§9, §10 item 6).

#### The unit ANCHOR — attributed, then USED as the test (M2 REPAIRED)

Revision 2 quoted the anchor here and then **never applied it**, substituting five criteria without
deriving them from it. Round 3 filed that, and it is repaired in three parts: the anchor is
**attributed**, its operative clause is **recorded as having no subject at 3-i**, and its residual
clause is **applied as the test** with the direction of its force stated.

**Attribution first, because revision 2 called it "the skill's definition" and round 3 called it
"the charter's", and it is neither loosely.** The anchor is the **run's**, from
`/engine-implementer`'s own SKILL.md — a **per-checkout file**, so it is cited with its checkout:

> **`.claude/skills/engine-implementer/SKILL.md:171`** in the worktree
> `/home/rajah/git/phase/.claude/worktrees/onstack-3a` (50907 B), **`:51`** in the main checkout
> `/home/rajah/git/phase` (35759 B) — **identical in the quoted body**, differing only in a trailing
> sentence (worktree *"the gate must not trip on it"*, main *"predictive triggers must not trip on
> it"*):
>
> ***"Unit anchor: one unit = one coherent mechanic/behavior implementable by a single
> skill-checklist pass (e.g. one `/add-engine-effect` traversal), regardless of how many lockstep
> layers that pass touches. A routine interactive effect wiring types/parser/resolver/frontend/AI is
> one unit — [the gate] must not trip on it."***

The phrase *"the charter's unit definition"* — which appears twice in the charter, at **`:1252` in
§5 (3-i's band) and `:1489` in §7 (3-iii's band)** — **refers to this anchor**; the
charter does not restate it (`grep -n 'checklist pass'` over charter rev 5 → **no hit**). Recorded
because M1 is what happens when a citation's owner is assumed.

**1. The anchor's OPERATIVE clause has no subject at 3-i, and that is measured, not argued.** §2
measures that **no skill checklist fires on 3-i** — every one of `/add-engine-effect`,
`/add-keyword`, `/add-trigger`, `/add-static-ability`, `/add-replacement-effect`,
`/add-interactive-effect`, `/casting-stack-conditions`, `/add-ai-feature-policy`,
`/add-card-data-pipeline`, `/add-engine-variant`, `/oracle-parser`, `/add-frontend-component` and
`/card-test` is **NO**, and the single **YES** is `/validate-cr-annotations`, which is
**cross-cutting** and fires on every unit alike. **So *"implementable by a single skill-checklist
pass"* has nothing to range over here: there is no checklist traversal to count, and the anchor's
canonical worked example (one `/add-engine-effect` traversal) has no analogue in a type-widening
sub-phase.** Revision 2 did not say this; it is said here, and it is why the five criteria exist at
all — **something has to do the work the anchor's operative clause cannot do at 3-i.**

**2. The anchor's RESIDUAL clause IS applicable, and its force runs in ONE direction.** The residual
clause is *"regardless of how many lockstep layers **that pass** touches"*, glossed by the anchor's
own example: a routine effect wiring **types + parser + resolver + frontend + AI** is **one** unit.
**That is an ANTI-INFLATION FLOOR — layer-spread must not multiply units — and it is not a merge
ceiling: it does not say that decisions which happen to be edited in the same file, or in adjacent
legs of one step, are therefore one mechanic.** Read as a floor, it does real work here and this
plan obeys it: **U1's nine paths across seven files and two languages are ONE unit**, which is
exactly the inflation the anchor forbids, and the plan has never split them.

**3. Applied as the test, U1/U3/U4 pass and U2 is the contested one — so U2 gets the test written
out.** U3 is a different type in a different file reached through a different production entry point
(`PersistedGameState`'s untrusted arm); U4 is three `const` declarations plus four consumers in four
files. **Both are separable passes under any reading, and round 3 agrees.** U2 is the display field's
serde attribute, and §7 **step 2** implements it interleaved with U1 — legs `[U1]` widen the field →
`[U2]` change its attribute → `[U2]` update its rustdoc → `[U1]` collapse the projection, **one
field, one file**. Three reasons it is still a unit, stated so a reviewer can attack them:

- **Co-location is not identity, per part 2.** The anchor forbids splitting one mechanic across
  layers; it does not require merging two decisions that share an editor's pass. Under a merge-
  ceiling reading the anchor would also merge U4's `manabrew` constant into U1's `manabrew` hoist —
  they are legs of one file's one pass too — and round 3 holds U4 separable **most strongly**. **A
  reading that produces that result is the wrong reading of the clause.**
- **Revert-independence runs the right way, and it is the Sizing section's own currency.** Revert
  U2's attribute alone and the tree still compiles, U1's type widening is still complete, **all
  seven of U1's rows stay green, and V-SERDE-SHAPE reds.** That is a behaviour tested independently
  of every other unit — and the skill's Sizing bullet names **under**-reporting as the failure mode
  (*"a plan whose body names N independently tested behaviors must not report fewer units"*). It
  names no penalty for the other direction.
- **The decision is forced by a measurement no other unit shares** — §4.1 ground 4's opposite-
  direction forcing at the two serde surfaces. That is criterion 2, and round 3 scrutinised it and
  **declined to fault it**.

**THE CASE AGAINST, which is round 3's and which I am not hiding.** Round 3 judged **T1 = 3 the
better reading** — U1 with D-SERDE-SHAPE as *the display destination's own registration surface*,
plus U3 and U4 — on exactly the step-2 interleaving above, and it is a defensible reading: the
attribute is on the very field U1 widens, and no executor would ever perform it as a separate pass.
**I keep 4 for three stated reasons, none of which is that round 3 is wrong about the interleaving.**
(i) The anchor's force is directional (part 2), so interleaving does not decide it. (ii) **The gate
is insensitive**: T2 = 9 < 13 fails the conjunction at 1, 2, 3, 4 and 7 alike, so neither count
changes a verdict, a scope path, a row or an edit — **round 3 says so itself, and that is why it
declined to file the count**. (iii) **Round 4 is the last round in the budget**, and folding U2 into
U1 would re-attribute two §6.10 rows, re-letter **every** carried `U2` reference — the set
`grep -n '\bU2\b'` returns over this document, a figure the next edit falsifies, so it is named by
its command and not by an integer (L1 REFORMULATED IN REVISION 4, §0.7) — re-open the B1 repair's
stated ground (that the non-type decisions **leave** U1), and re-close a
15-row tally — **churn with a live chance of a fresh bookkeeping error, bought for no change in any
verdict.** If a round-4 reviewer prefers 3, **the move has a PRECONDITION and round 2 made it one:
folding D-SERDE-SHAPE — a NON-TYPE decision — back into U1 reinstates exactly the subject of round
2's BLOCKING finding B1 (a type-scoped warrant holding a non-type decision), so U1's warrant must be
widened FIRST. A reviewer who takes the move on the word "mechanical" alone re-opens a blocking
finding** (L6, stated here in revision 4 — §0.7). **With that precondition met**, the move is
mechanical and nothing else in the plan depends on it: **U1 absorbs V-C1-DISP and V-SERDE-SHAPE,
the tally closes 9 + 2 + 4 = 15, the V-C1
split SURVIVES** (V-C1-DISP is then U1's surface and V-C1-FENCE U3's, so row→unit stays a function),
**and T2 = 9, margin 4 and the FAILS verdict are untouched.**

#### Unit list — **T1 = 4** (was 2; round 2 derived the consequence as 3–4; round 3 prefers 3 and did not file it)

Each of the four below was tested against **all five** of revision 1's U2 criteria, one at a time,
**and then against the anchor above.**

| unit | the decision it is | registration surfaces | discriminating test(s) |
|---|---|---|---|
| **U1 — the nine type destinations widen in LOCKSTEP** | the type widening itself: three declared types become `Option`-shaped, every reader consumes the `Option`, the bridge that stood in for the absent arm is deleted | the three declared types (`StackEntryDisplay.controller`, `StackResolutionEntryFence.controller`, `UnknownController`'s payload); `capture`'s re-pointing at the total accessor; **the hoisted-`let` reader SHAPE** at every non-field destination (§4.3.2); the bridge's deletion and its six occupancy kinds; the display mirror's rustdoc; the four falsified arrow-target tag spellings | **V-RC**, plus V-DEST, V-MIRROR-i, V-CENSUS-i, V-NOTOTAL, V-PROSE-i, V-C3 — **7** |
| **U2 — the display field's absence WIRE SHAPE** (D-SERDE-SHAPE, §4.2) | `#[serde(default, skip_serializing_if = "Option::is_none")]`: `None` is an **absent key**, never `null` | the field's serde attribute; the field's rustdoc's stated reason for retaining `default`; the mirror's **derived** shape | **V-SERDE-SHAPE**, plus **V-C1-DISP** — **2** |
| **U3 — the fence's decode ADMISSION** (D-FENCE-ADMIT, §4.1) | route (i) = the charter's (γ): a missing key is refused, `null` decodes to `None` | the field's `#[serde(deserialize_with = "deserialize_fence_controller")]` **with no field-level `default` and no container-level `default`** (L9); the helper fn; the serialize-side `null` shape (the deliberate **absence** of a `skip_serializing_if`, which is a decision, not an omission) | **V-FENCE-ADMIT**, plus **V-C1-FENCE** — **2** |
| **U4 — the rendered-absence VOCABULARY** (D-ABSENT-VOCAB, §4.3) | three named absence words, deliberately **non-uniform**, one shared across the two human-facing renders | `ABSENT_CONTROLLER_LABEL`, `ABSENT_CONTROLLER_FINGERPRINT` (both `pub`, in `game_state.rs`), `ABSENT_CONTROLLER_ID` (file-private, in `manabrew-compat`); **the absent ARM of each of the four hoisted `let`s** — the four production entry points where a word enters | **V-ABSENT-SPELL**, plus V-C5, V-T3-LLM, V-C4 — **4** |

**Each of the three non-U1 units qualifies on all five criteria as those criteria are read below —
and criterion 3 is now read ONE way for all three cells, which is M2's other half.**

> **CRITERION 3, DISAMBIGUATED AND READ ONCE (M2 REPAIRED).** Revision 2's table applied criterion 3
> under **two incompatible readings in the same row**: U2 satisfied *"its own production entry
> point"* **with** `derive_views`, while U4's cell made **distinctness from** `derive_views` the
> satisfying fact. Under the *distinct* reading U2 fails and the "all five" claim is false; under the
> *has-one* reading U4's parenthetical does work the criterion does not license. **This revision
> adopts the has-one reading for every cell** — criterion 3 is *"the production entry point this
> unit's own discriminating test enters through"* — **and records plainly what follows: so read,
> criterion 3 CANNOT DISCRIMINATE any decision from U1.** It is kept because the Verification Matrix
> requires every unit's production entry point to be **named** (and §6.10's rows do name them), not
> because it separates anything. **The discriminating weight is carried by criterion 2** — the
> measured non-uniformity across U1's destinations — **which is the criterion round 3 scrutinised and
> declined to fault.** U4's *"none of which is `derive_views`"* observation is **true and is retained
> one row up, under criterion 2**, where distinctness across destinations is exactly what is being
> asserted. **With criterion 3 read this way, "qualifies on all five" is true as stated for all
> three units**, and no cell's reading contradicts another's.

| criterion | U2 (display wire shape) | U3 (fence admission) | U4 (vocabulary) |
|---|---|---|---|
| **1. not a type** | a serde absence **shape** is not a type | a decode **admission** is not a type | a rendered **spelling** is not a type |
| **2. the other destinations do not carry this decision** | the fence carries the **opposite** decision for a **measured** reason (§4.1 ground 4); `UnknownController` crosses **no serde boundary at all** (`:1394`, mirror sweep exit 1) | same, from the other side | **the sharpest case:** §4.3.4 warrants the four spellings as deliberately non-uniform (`""` / `"no controller"` / `"none"`), two of them running in **opposite** directions on the same non-seat axis (emptiness vs character witness) — **by criterion 2's own logic the vocabulary is LESS unified than the fence's admission**. **And its four entry points are four destinations OTHER than the display projection** (`scenario`, `information_fingerprint`, `render::game`, the manabrew encode — **none of which is `derive_views`**): relocated here from criterion 3, because *distinctness across U1's destinations* is criterion 2's assertion, not criterion 3's |
| **3. its own production entry point** — read ONCE, as *"the entry point its own discriminating test enters through"*; **non-discriminating by construction** (see the box above) | `derive_views` | `PersistedGameState`'s **untrusted** arm (`:16625-16642`) → `decode_persisted_resolution_state` → `StackResolutionSession.entries` | **four:** the `scenario` snapshot, `information_fingerprint`, `render::game`, and the manabrew encode |
| **4. its own revert-failing assertion + hostile fixture** | V-SERDE-SHAPE; the live decode leg at `derived_views.rs:6302-6304` | V-FENCE-ADMIT's legs + the two existing refusal legs | V-ABSENT-SPELL / V-C5 / V-T3-LLM, with a **measured live hostile**: `owner_id`'s `.unwrap_or_default()` at `manabrew-compat/src/lib.rs:3603-3605` |
| **5. its own registration surfaces, none of which is any destination's type** | the field attribute + the rustdoc's stated reason | the attribute + helper fn + the deliberate absence of `skip_serializing_if` | **three `const` declarations + four hoisted absent arms** |

**U1 is NOT re-tested against those criteria, because U1 is the thing the DISCRIMINATING ones
distinguish FROM** — criteria 1, 2, 4 and 5; criterion 3 distinguishes nothing, by construction, and
is recorded above as a naming requirement rather than a test. U1's
warrant is the one round 2 found sound and it is restated here **unchanged and unwidened**: the nine
paths are one mechanic's destinations and mirrors, and they **cannot change shape independently,
because each one's type *is* the accessor's return type.** Round 1 and round 2 both verified the
lockstep — **no FORCED reader of `StackEntryDisplay.controller` or of the fence's controller outside
the nine paths** (L7's wording repair: round 2 found `client/src/components/stack/StackEntry.tsx:210`
is an **unforced** reader outside them, chartered to 3-ii; I re-read it, §5.4). **The one-unit reading
holds for the nine type destinations and reaches nothing else.**

#### The row→unit attribution rule, stated because B1's second half turns on it

Round 2's second finding in the same table: V-C1 asserted *"`StackEntryDisplay`'s **and** the fence's
`Serialize`"* — **one row, two units' registration surfaces** — while being attributed to U1 alone,
and V-FENCE-ADMIT carried a serialize-side leg of its own. **Repaired by splitting the row:**

> **V-C1 is SPLIT into V-C1-DISP (U2's serialize surface) and V-C1-FENCE (U3's serialize surface).
> This is a SPLIT, not a new assertion: the same two assertions are made, now in two rows, each
> attributed to the unit whose surface it asserts. Row count goes 14 → 15 and the bookkeeping closes
> at 15.**

> **ATTRIBUTION RULE, applied to every row in §6.10:** *a row is attributed to the unit whose
> registration surface its **revert-failing assertion** reds on. Where a row's **instrument** also
> sweeps a second unit's surfaces, that is recorded in the row, and the attribution follows the
> assertion, not the sweep.*

Two rows invoke the second clause and both say so in §6.10: **V-NOTOTAL** (its assertion is that no
rewritten reader line totals the `Option` — a property of **U1's hoist shape**; its instrument also
sweeps the windows that contain **U4's** absent arms) and **V-CENSUS-i** (its assertion is that the
census is green after 3-i's in-scope edits and that every rewritten arrow-target **type** spelling is
corrected — **U1**; its per-root reach-guard row depends on **U4's** placement). No row is attributed
to two units, and no unit's warrant is stretched to cover a row it does not reach.

**Bookkeeping: 7 + 2 + 2 + 4 = 15, and §6.10 lands exactly 15 rows in 3-i.** Every row is attributed
to **exactly one** unit; every unit has **at least one** discriminating test; and no behaviour the
plan's body names as independently tested sits outside a unit. **That is the consistency check, and
it now closes at the layer round 2 found it open.**

#### Inter-unit dependency edges

- **U1 → U2**, **U1 → U3**, **U1 → U4** (infrastructure → consumer, all three): none of the three
  decisions has a **subject** until U1 widens the relevant declared type to `Option`-shaped. So §7
  orders the field edits before the serde attributes, and the type widenings before the hoists.
- **U3 depends on U1 narrowly and on nothing else:** its attribute is meaningless on a `PlayerId`
  field, and it interacts with U2 only by **contrast** (§4.1 ground 4), never by sequencing.
- **Inside U4:** the three constants are declared before their four consumers (step 3.3 before
  step 5).
- **Outbound edges are the seam:** all four units are infrastructure for **3-ii's** consumer phase
  (the `StackEntry` field's widening, the constructor, the wire mirror, the first board on which any
  absence is observable); **U3 additionally** for **phase 4's** enforcing restore gate; **U4
  additionally** because 3-ii's behavioural assertions **import its constants** rather than
  re-transcribing the spellings (§4.3.1).

#### Expected scope-path count under the phase-fit counting rule

**T2 = 9**, unchanged from the charter, from revision 0 and from revision 1. The nine **production**
paths:

| # | path | why |
|---|---|---|
| 1 | `crates/engine/src/types/game_state.rs` | the fence's field + **U3's attribute and helper fn**; **two of U4's three absence constants**; `capture`; the bridge's deletion; its two inline-test callers; its two rustdoc cross-references; its three name-free prose referents; the fence's term-3 tag |
| 2 | `crates/engine/src/game/derived_views.rs` | `StackEntryDisplay.controller` + **U2**; the projection collapse; **two** falsified arrow-target spellings; the relocated clippy measurement; one forced inline literal |
| 3 | `crates/engine/src/game/scenario.rs` | the scenario render (U1's hoist + U4's `ABSENT_CONTROLLER_LABEL`) |
| 4 | `crates/engine/src/game/stack.rs` | the replay-invariant error's payload site + its falsified arrow-target spelling |
| 5 | `crates/engine/src/types/resolved_commands.rs` | `UnknownController`'s payload **and its `#[error]` template** |
| 6 | `crates/manabrew-compat/src/lib.rs` | the pinned-protocol encode + **`ABSENT_CONTROLLER_ID`** |
| 7 | `crates/phase-llm/src/render/game.rs` | the `seat_label` call site |
| 8 | `crates/phase-llm/src/game_decision.rs` | the decision fingerprint |
| 9 | `client/src/adapter/types.ts` | the **display** mirror's rustdoc (`:2309-2311`), per R1 + U2 |

**Excluded outright:** `crates/engine/tests/integration/` (test directory). Test files that are real
edits and add no path: `cr733_resolved_stack_push.rs`, `spell_controller_is_derived.rs`,
`combat_damage_stack_object.rs`, `stack_entry_controller_classification_census.rs`. **Not
`fantastic_four_bounded_loop.rs`** — measured to name no 3-i subject (§1.3).

**`client/src/adapter/types.ts` counts as its own path.** Per R2-D this is not merely the conservative
direction but **the only reading the grouping clause supports**: round 13 `:2956-2957` says *"No run
in this charter carries a committed generated artifact or an i18n mirror,"* `protocol:generate` emits
only `client/src/adapter/generated/interaction/` (`client/package.json:13`), and `types.ts` is
neither a committed generated artifact nor a same-basename locale mirror. **The clause has no subject
here.** Per-phase scopes may overlap: `types.ts` in both 3-i and 3-ii is correct and is **not** a
double-count.

**Inline `#[cfg(test)]` modules add no path and excuse no enclosing file** (reading X, settled at
round 13 `:2976` — *"neither separate paths nor test **files**"*). This matters because **U4's**
spelling-pin assertions live in the **inline** test modules of paths #3, #6, #7 and #8 (each of which
already has one — measured: one `#[cfg(test)]` in each of `scenario.rs`, `render/game.rs`,
`game_decision.rs`, `manabrew-compat/src/lib.rs`). All four files are already counted, so **no path
is added**, and reading X is applied rather than leaned on.

**No protocol-version surface is in this list**, so §1.1's exclusion moves nothing (checked member by
member: none is a version constant, script or pin, and `types.ts` changes a serialized type's mirror,
which the clause's own final proviso keeps counting).

#### Derivation of 9, and whether revision 2's scope differs — **it does not, and T1 = 4 does not re-fire the conjunction**

**T2 = 9, margin 4 under the T2 ≥ 13 threshold. T1 ∧ T2 FAILS, and it fails at ANY T1** — T2 is the
binding constraint, and the only route to a second-level firing is 3-i acquiring **4** further scope
paths. **Round 2 re-derived T2 over its own independent sweep and found NO TENTH production path**
(labelled borrowed, listed in §5.4's round-2 table at the `StackEntry.tsx` row's neighbours):
`crates/lobby-broker/src/protocol.rs:903` and `client/src/network/protocol.ts:520` name
`StackEntryDisplay.controller` in **prose only** (version-history blocks, the latter already phase
4's by §8); `crates/engine/src/game/visibility.rs:8122-8123`,
`crates/server-core/src/session.rs:9429-9430` and `crates/engine/src/game/period_confirm.rs:2350`
construct fences **only through `capture`**, whose signature does not change;
`client/src/components/stack/StackDisplay.tsx` and `StackTargetArcs.tsx` carry **zero** `controller`
tokens; `crates/engine-wasm/src/lib.rs:4165` is a comment.

**I re-derived over my own scope list, and every element of revision 2 lands inside a path already
listed:**

- §1.1's **two extra falsified arrow-target spellings** → `derived_views.rs`, path **#2**.
- §4.1's **U3 attribute + helper fn** → `game_state.rs`, path **#1**.
- §4.3.1's **two engine absence constants** → `game_state.rs`, path **#1**; **`ABSENT_CONTROLLER_ID`**
  → `manabrew-compat/src/lib.rs`, path **#6**. *(A dedicated vocabulary module would have been a
  tenth path; declined with its reason in §4.3.1.)*
- §4.3's **four spelling-pin assertions** → inline `#[cfg(test)]` modules of paths **#3, #6, #7, #8**
  (reading X: no path added).
- §4.5's **relocated §(c) prose key** → the **census**, test-excluded.
- §5.1's **per-root reach-guard** → paths **#6, #7, #8**.
- §5.3's forced `StackEntryDisplay` literal → `derived_views.rs`, path **#2**.
- **NEW in revision 2 — MG2's production-vehicle fixture** → `game_state.rs`'s **inline**
  `#[cfg(test)]` fence module, path **#1**, already counted, reading X applied.
- **NEW in revision 2 — the T1 repair itself** → **a document change only**. Splitting V-C1 into
  two rows and re-attributing fourteen surfaces across four units **adds no code, no file and no
  path**; it changes which unit a surface is filed under, not what is edited.
- §1.3's `owner_printing_carriers.rs` → **not forced**, and a test file besides.

**NO FINDING AND NO ADDITION IN THIS REVISION ADDS A SCOPE PATH, and that is the enumeration rather
than an assurance.**

### 6.3 Building Blocks

Composed from, not duplicated:

| block | used for |
|---|---|
| `StackEntry::by_default_controller() -> Option<PlayerId>` (`game_state.rs:21896-21898`) | **the single source of absence at every destination.** Already `Option`-returning and total; 3-i adds no accessor and changes no signature |
| `announcement_window_controller(state, entry) -> Option<PlayerId>` (`derived_views.rs:2853-2866`) | the display destination's authority. **Body unchanged** — after the collapse its `Option` flows straight into the widened field |
| `StackResolutionEntryFence::capture` (`game_state.rs:21426+`) | re-pointed at the total accessor. **Signature unchanged**, so none of its **24** call sites is forced (measured; `engine.rs:11883` is production, not test — R2-B) |
| **`deserialize_required_chosen_tappers` (`game_state.rs:10916-10922`) as the PATTERN for U3's helper** | **(γ)'s mechanism, borrowed as a pattern from the same file**: a three-line `deserialize_with` whose body is `Option::<T>::deserialize(deserializer)`, which makes a missing key a hard error while `null` decodes to `None`. 3-i adds `deserialize_fence_controller` in the same shape rather than inventing a mechanism — and **does not** generalise the two into one helper, because they return different types and a generic one would be `Option::<T>::deserialize` with extra steps |
| **`FormatConfig`'s field-level `deserialize_with` under `#[serde(remote = "Self")]` (`format.rs:593` + `:609`) as the COMPOSITION proof** | **NEW in revision 2 (MG3).** Not borrowed as a pattern — borrowed as the **measurement** that the attribute composes with, and is honoured under, the fence's container attribute, on a struct with the fence's own delegate-then-validate architecture (§3.5). It is **not** the missing-field proof; that is `chosen_tappers`' |
| the fence's existing `impl Deserialize` (`:21417-21425`) | **left as it is.** Round 1 is right that this body cannot distinguish absent from `null`; 3-i therefore adds **nothing** here and puts the distinction at the field attribute. `normalize_decoded_target_pins()` keeps its subject (the pin list alone) |
| `serde::de::Error::missing_field`, raised by `serde_derive` itself | (γ)'s refusal, with the same constructor and argument the derived impl used today, so the error text is unchanged — which is what makes "the admission is preserved" **assertable** rather than claimed. **Note after MG2: the error TEXT is no longer what discriminates** (§6.10 leg (a)) |
| `encode_player_id(id: PlayerId) -> String` (`manabrew-compat/src/lib.rs:3062`) | the manabrew present arm. **Signature unchanged** — the `Option` is consumed at the call site |
| `seat_label(player: PlayerId, viewer: PlayerId) -> String` (`render/game.rs:86`) | the LLM render's present arm. **Signature unchanged** (Note 1's universal over the **11** other call sites) |
| `#[serde(default, skip_serializing_if = "Option::is_none")]` | **U2's** absence shape — the struct's own convention over its **6 `Option`-BEARING fields, 6 of 6** (CMD-OPT; population named per N6) |
| `#[serde(transparent)] PlayerId(pub u8)` (`phase-ast/src/types/player.rs:31`) | why **no serialized byte moves** on the encode side, and why D-ABSENT-PROPERTY's image is finite, closed and provable |
| the in-code `DEFERRED(phase 3-ii)` statement form | the strict-failure marker on every dead `None` arm, **in the form the bridge's own rustdoc already uses** |
| **`chosen_tappers_pre_option_wire_shape_is_rejected` (`game_state.rs:46527-46618`) as the TEST shape for V-FENCE-ADMIT** | its legs **in its order** — reach-guard first; the serialize-side `null` assertion with its **`.as_object().get()`-not-indexing** vacuity guard; and — **the half revision 1 summarised away and MG2 recovers** — a **DIFFERENTIAL** missing-key leg: a fixture that *decodes* (`answered_zero`), a **navigated** `.remove(key)` into the owning object (`:46607-46611`), then `from_value::<PersistedGameState>` + `expect_err`. Reused in structure, **not** in its reliance on a unique field name |
| **`game_state.rs:49770-49779`'s session fixture** (`state.stack_resolution_session = Some(StackResolutionSession { entries: vec![StackResolutionEntryFence::capture(&entry)], … })`) | **NEW in revision 2 (MG2(b)): the production VEHICLE's fixture art, already in the file 3-i is editing.** With `:23779-23781`'s field (`skip_serializing_if = "Option::is_none"`, **no rename**) the wire path to the fence is `["stack_resolution_session"]["entries"][0]`, and `PersistedGameState::capture` (`:16646`) with `serde_json::to_value` is the serialize half (existing art at `:47601`) |

**One new named thing is proposed and justified: U4's three constants** (§4.3.1). They are not a
helper — no logic, no parameter — they are the destination-side **vocabulary** the charter attributes
to this plan, named so that (a) the 3-i assertion pins the production constant's value, (b) the "two
human-facing renders, one absence word" decision becomes structural rather than coincidental, and
(c) every absent-arm literal leaves the census's scanned window.

**No new FUNCTION is justified and none is proposed** beyond U3's three-line `deserialize_with`
helper, whose shape is copied from the same file. Specifically, I considered and **rejected** a
shared `fn render_absent_controller() -> &'static str`. It would unify four spellings that are
deliberately **not** uniform, each warranted by its own destination's schema or register; it would
either force one spelling onto all four — overriding B-C's measured warrant at manabrew — or take a
parameter and earn nothing. **And it would break §5.1's constraint**, by moving the reader needle out
of two crate roots into whichever crate declared the helper. **The constants do not have that
defect**, and the difference is the point: a `const` is read at its use site and moves no needle,
while a function call would relocate the reader line. *(That this rejected helper would collapse U4's
four separately-warranted entry points into one is, after §6.2's repair, a second reason to reject
it: it would be a real unit merge, not a tidy-up.)*

### 6.4 Logic Placement

| piece | placed in | justification |
|---|---|---|
| "is there a controller?" | **`engine`**, in `by_default_controller` — unchanged | already the single authority. 3-i adds no second source of the answer |
| the display field's absence **shape** (U2) | **`engine`**, as a serde attribute in `derived_views.rs` | the shape is the engine's declaration; the mirror *derives* from it. This is why U2 decides the pair and the mirror follows |
| the fence's decode **admission** (U3) | **`engine`**, at the fence's own **field attribute** — one layer below the delegating `Deserialize` | the engine owns replay authorization. **The layer matters and round 1 is why:** the delegating impl receives a `Deserializer`, so absence-vs-`null` is information it no longer has; the field attribute is the lowest layer that still has it. Phase 4's *enforcing* chokepoint is a different layer and is deferred there |
| the **human-facing** absence word and the **memo-key** absence token (U4) | **`engine`**, as `pub const`s beside `by_default_controller` | the engine owns the vocabulary it renders, and the shared constant is what makes the uniformity structural. Both consumers already import from this module |
| the **foreign protocol's** absence encoding (U4) | **`manabrew-compat`**, file-private beside `owner_id`'s warrant | `""` is upstream's schema default, not a game rule. Putting it in the engine would make the engine declare a manabrew-schema fact |
| each rendered absence **decision site** (U1's shape, U4's word) | **at the consuming destination**, in `engine`/`manabrew-compat`/`phase-llm` | each destination's `match` consumes its own `Option` where the render happens; centralizing the *decision* would break §5.1 |
| the diagnostic's rendered form | **`engine`**, via the derived `{0:?}` on the widened payload | the site's own tag requires a render that SHOWS absence; the derived render satisfies it on both arms, so no bespoke `Display` is warranted |
| the display mirror | **`client/src/adapter/types.ts`**, rustdoc only | a translation of one engine declaration. **No frontend logic**: the component is 3-ii's, and 3-i computes, derives and infers nothing in TS |

**The frontend stays a display layer.** 3-i's only client edit is a *doc* correction on a declaration
whose *type* is already right. No TS code computes, derives or re-interprets anything. **And L7's
reader is the test of that claim rather than a counterexample to it:** `StackEntry.tsx:210`'s
`details?.controller ?? entry.controller` is frontend logic of exactly the kind this project forbids,
it is **pre-existing**, and it is chartered to **3-ii** — which is the phase that can make `None`
reachable and therefore the phase where the `??` stops being a structural fallback and starts being a
semantic choice. 3-i does not touch it, and §8 records it as 3-ii's.

### 6.5 Rust Idioms

- **Exhaustive `match` over the `Option`, never a totaling.** The census's `FORBIDDEN` arm
  (`[".unwrap_or(", ".unwrap_or_default(", ".unwrap_or_else("]`, verbatim at `:2477`) governs every
  reader line in the four walked roots, and `has_identity_map_arm` additionally closes all four
  `map_or`/`map_or_else` identity spellings. **No `expect`, no `unwrap`, no `unwrap_or`** — and a
  hoist of the same totaling one statement up is a way **around** the prohibition, not a way to
  satisfy it (census `:3143`: `unwrap_or(self_seat)` *"answers false BY ACCIDENT"*). §4.3's hoist
  moves a **`match`**, not a totaling.
- **Typed `Option<PlayerId>`, never a sentinel.** The `PlayerId::default()` = seat 0 trap is the thing
  being removed, and the mirror's own comment names it.
- **Named constants, never repeated literals** — U4. A repeated `"no controller"` at two destinations
  in two crates is a coincidence the type system cannot defend; one `pub const` is the same decision
  made once.
- **Existing type reuse over new types.** Zero new types, zero new enum variants, zero new functions
  beyond U3's three-line `deserialize_with` helper; three field-type widenings, one payload widening,
  two serde attribute changes, three constants, one `let` binding per rendered destination.
- **No `bool` introduced anywhere.** U3's helper introduces no predicate at all — it delegates to
  `Option::<PlayerId>::deserialize`, and the refusal is `serde_derive`'s own, which is strictly
  better than a hand-written `is_none()` check because it cannot be satisfied by the wrong input
  class. *(That is revision 1's repair of round 1's B1, and it stands.)*
- **Idiomatic receiver naming is overridden by a measured constraint in exactly one place** (§4.1):
  the pre-existing binding in the fence's `Deserialize` keeps the name `fence`, because
  `entry`/`stack_entry` would join the census's defining-module key in a non-exempt function.
- **Binding names at the four hoists are chosen for the reader, not for brevity:** `controller_id`
  (matching the field it initializes), `controller_phrase`, `controller_label`, `controller_token`.
  Revision 0's `let seat = …` at `render/game.rs` is **renamed to `controller_label`** because it
  shadowed the arm's own `Some(seat)` binding.

### 6.6 Nom Compliance

**N/A — stated rather than omitted, with its measurement.** No file under a parser root changes.
3-i's nine paths are under `crates/engine/src/types/`, `crates/engine/src/game/`,
`crates/manabrew-compat/src/`, `crates/phase-llm/src/` and `client/src/adapter/`. **No Oracle text is
parsed, accepted or classified, and no detection, dispatch or classification step is added
anywhere.** No `contains()`/`starts_with()`/`find()` is introduced for parsing dispatch, because
there is no parsing. (Recorded so the N/A is not mistaken for an oversight: the parser now lives in
`phase-parser`, not `crates/engine/src/parser/`, so CLAUDE.md's helper table is stale on that path —
irrelevant here.)

### 6.7 Extension vs Creation

**Pure extension, and the extended pattern names its own terminus.** 3-i creates no pattern. It
executes the step three separate in-code declarations already describe:

- `derived_views.rs:2811-2812` — *"When `StackEntryDisplay.controller` widens, this arm and the bridge
  both disappear."*
- the bridge's rustdoc (`game_state.rs:21962-21973`) — *"THE ONLY ADMISSIBLE REPAIR OF THIS FUNCTION
  IS ITS DELETION, once the last destination has widened … A later phase's plan must enumerate this
  function's call sites and account for each."* **That enumeration is §1.2 + §7, keyed to CMD-16
  rather than to the rustdoc's own figure**, which the rustdoc itself refuses to state.
- `announcement_window_controller`'s rustdoc (`:2851-2852`) — *"`None` is UNREACHABLE in this phase
  and becomes reachable in phase 3."*

**And the one decision no document prescribes — (γ) — is an extension rather than an invention, and
after MG3 that claim is stronger again.** Route (i) is **the same mechanism this file already uses
for the identical semantic on the same production restore path** (§3.4) — a field-level
`deserialize_with` with no `default`, a three-line helper, and a pinning test in the shape of
`chosen_tappers_pre_option_wire_shape_is_rejected` — **and the composition it needs with the fence's
own container attribute is in-repo art two files away** (§3.5). **3-i copies two established in-repo
conventions rather than extending the architecture.**

### 6.8 Analogous Trace

**Named feature and full path: §3.1** — phase 1's extraction of `announcement_window_controller` and
its `Option<PlayerId>` return, traced `game_state.rs:21896-21898` → `derived_views.rs:2853-2866` →
`derived_views.rs:2778-2825` → `game_state.rs:21973-21975` →
`stack_entry_controller_classification_census.rs` (`:980-993`, `:2477`, `:3508-3522`, `:3298+`) →
`spell_controller_is_derived.rs:2320-2331`. Four further traces: **§3.2**
(`ReplacementCondition::FirstTokenCreationEachTurn.active_player_req` — U2's serde shape and
V-C1-DISP's literal-value discipline), **§3.3** (`StackObjectDto.owner_id` — the foreign absence
encode), **§3.4** (`PendingManaAbility::chosen_tappers` — **U3's mechanism, its test shape, and the
DIFFERENTIAL discipline MG2 recovers**), and **§3.5** (`FormatConfig` — **`deserialize_with` under
`remote = "Self"`, which discharges A6**, new in revision 2).

### 6.9 Variant Discoverability

**`/add-engine-variant` does not fire** (§2): 3-i adds no enum variant. A **payload widening of an
existing variant is not a sibling addition**, so the parameterization filter and the sibling-cluster
smell have no subject, and the categorical-boundary check has nothing to place. Confirmed by sweep:
`git grep -n "UnknownController" -- crates client` → 4 occurrences, none new. `cargo engine-inventory`
was **not** run and is **not** load-bearing; `data/engine-inventory.json` is gitignored and its
contents at this base are a stated cannot-answer. Phase 4 adds a *new* replay-invariant error variant
to the same file and runs the gate there.

### 6.10 Verification Matrix

Every negative names its **paired positive reach-guard**. Rows whose discriminating test structurally
cannot exist until a later phase lands are written `DEFERRED(phase n)` with the landing phase
**named**. **Unit attribution is in the last column, under §6.2's stated attribution rule.**
**V-C1 is SPLIT into V-C1-DISP and V-C1-FENCE** — a split, not a new assertion — so 3-i lands **15**
rows.

| row | changed seam / fn | production entry point | test (add/update) | revert-failing assertion | sibling / negative | hostile fixture + first production branch reached | status / unit |
|---|---|---|---|---|---|---|---|
| **V-C1-DISP** | `StackEntryDisplay`'s `Serialize` | `derive_views` | **update** `deterministic_game_state_serde.rs` (new leg, modelled on `first_token_creation_each_turn_…` at `:2717-2745`) | the expected value is a **literal** `serde_json::json!({… "controller": 0 …})`, **never a re-serialization**; reds if the display attribute emits `null` or omits a **present** key | `PlayerId(0)` specifically → literal `0`, **not** an absent key and **not** `null` — the seat-0 sharpness | **present-controller board**, reaching the display field's `skip_serializing_if` → `Option::is_none` → `false` branch | lands here. **SERIALIZE-SIDE ONLY**; the decode side is V-SERDE-SHAPE's. **U2** |
| **V-C1-FENCE** | the fence's `Serialize` | `StackResolutionEntryFence::capture` | **update** `deterministic_game_state_serde.rs` (sibling leg) | the fence's **present** seat still serializes as the bare literal `n`, asserted against a **literal** `json!`; reds if a `skip_serializing_if` is added or if the present arm's encoding moves | the fence's **absent** encoding (`"controller": null`) is V-FENCE-ADMIT's; this row asserts only that the **present** arm is byte-stable | **present-controller board** through `capture`; first branch reached: the derived field serializer for a `Some(_)` under `remote = "Self"` | lands here. **SERIALIZE-SIDE ONLY.** **U3** |
| **V-FENCE-ADMIT** | the fence's **field attribute** `#[serde(deserialize_with = "deserialize_fence_controller")]` + the helper fn (**not** the delegating `impl Deserialize`, which cannot see the distinction) | `PersistedGameState`'s **raw/untrusted** dispatch (`:16625-16642`) → `decode_persisted_resolution_state` → `StackResolutionSession.entries` | **add** to `game_state.rs`'s inline fence module, **in the leg ORDER of `chosen_tappers_pre_option_wire_shape_is_rejected` (`:46527-46618`)** | **TWO legs, and both are the decision.** **(a) a payload MISSING `controller` is REFUSED — and MG2 REPAIRED: the discriminating power is a DIFFERENTIAL, not an error token.** Asserted through **two vehicles**: **(a1) the PRODUCTION vehicle** — build a `PersistedGameState` whose `stack_resolution_session` carries one captured fence (art at `:49770-49779`), serialize it, **assert it DECODES** (the differential's baseline), then **navigate** to `["stack_resolution_session"]["entries"][0]`, remove **only** `"controller"` there, and `from_value::<PersistedGameState>` → `expect_err`. Because the sole mutation is the fence's own key and the identical payload decoded with it present, the refusal is attributable **by construction**. **(a2) the BARE vehicle** — `from_value::<StackResolutionEntryFence>` on the same object with the key removed, which pins the field attribute at the type level with no state scaffolding. The token check `err.to_string().contains("controller")` is kept on **both** as a **cheap secondary assertion, explicitly NON-DISCRIMINATING on its own**: measured, `crates/engine/src/types/` declares **33** `pub controller: PlayerId,` fields, **none** serde-attributed, so all 33 are required and all yield the identical `missing field \`controller\`` text (§1.2). **(b) a payload carrying `"controller": null` DECODES to `None` and ROUND-TRIPS** — reds under revision 0's stricter arm and under (β). Both legs red under (α)/(β) and red if the attribute is dropped **or if a container-level `default` is added** (L9) | **(γ)-as-defined chosen; α/β recorded with their arguments and their V-RT3 truth table (§4.1).** The `null` leg is the **discriminator** V-RT3's forged-payload leg presupposes | **PAIRED POSITIVE, asserted FIRST (the borrowed test's own discipline): `game_state.rs:47770-47772`'s `let resaved: StackResolutionEntryFence = from_value(to_value(&fence))` + `assert_eq!(resaved, captured)`** — a well-formed payload still decodes and still compares equal. **Serialize-side vacuity guard, carried verbatim from the borrowed test:** assert `None` emits `Value::Null` via `.as_object().expect(..).get("controller")`, **never `Value` indexing**, because indexing a MISSING key also yields `Value::Null` and would make the probe vacuous against exactly the `skip_serializing_if` (β) would add. **Multi-authority hostile:** the two existing refusal legs asserted **unchanged** — the ambiguous leg (`let` at `:47778`, assertion `ambiguous.contains("legacy")` at `:47781`) and the forged-pin leg (`let` at `:47785`, assertion `identity.contains("different object")` at `:47788`). *(Round 2 cited `:47779`/`:47786`, the mid-statement lines; both coordinate sets name the same two statements, which is why this plan keys them by content.)* **Fixture technique is existing art in the same test:** `legacy.as_object_mut().unwrap().remove("target_pins")` at `:47745` is the shape, and `:47747-47752` is the shape for the **navigated** removal. First branch reached: `serde_derive`'s generated `missing_field("controller")` arm for a field carrying `deserialize_with` | lands here. **Records that NO existing test pinned the old refusal** (§1.2), so this row is the first pin on this admission. **No longer A6's settler** — A6 is MEASURED by reading (§3.5). **U3** |
| **V-SERDE-SHAPE** | `StackEntryDisplay.controller`'s serde attribute | `derive_views` | **update** `derived_views.rs`'s inline module | the absence shape is **stated with its alternatives**; the mirror's shape is **derived** from it; the decode consequence is stated **type-caused** (§9/B4) | the convention is asserted by **CMD-OPT over the 6 `Option`-BEARING fields (6 of 6)** — **population named** (N6) — **not** by a transcribed member list | **PAIRED POSITIVE / reach guard:** a present controller still serializes as the bare literal `n`. **Decode leg already in the tree:** `derived_views.rs:6302-6304` decodes `{"source_name":"Spell","kind_label":"Spell"}` — no `controller` key — and passes under every branch (§4.2). First branch reached: serde's `missing_field` helper → `Option` → `None` | lands here. **U2** |
| **V-ABSENT-SPELL** | **U4's three constants** | `derive_views`/`scenario` snapshot; `information_fingerprint`; `render::game`; the manabrew encode | **add** one assertion block per destination, in that file's **existing** inline `#[cfg(test)]` module | **assertions over PRODUCTION CONSTANTS, not over literals the test writes:** `ABSENT_CONTROLLER_LABEL.chars().any(\|c\| !c.is_ascii_digit())`; `ABSENT_CONTROLLER_FINGERPRINT.chars().any(\|c\| !c.is_ascii_digit())` **and** it contains no `' '` and no `':'`; `ABSENT_CONTROLLER_ID.is_empty()`. Each reds if its production constant changes to a digit string, and the fingerprint's reds if it acquires a space or a delimiter | `""` satisfies D-ABSENT-PROPERTY **by emptiness**, so the manabrew spelling and the property are consistent rather than in tension. **The row states the property's extent:** it does **not** red on `"no controller"` → `"P0"`, because `"P0"` genuinely satisfies the property | **PAIRED POSITIVE:** a present controller on the same board renders its digits (`"0"`–`"255"`), asserted in the same block. First branch reached: the hoisted `match`'s `Some(seat)` arm | lands here. **L10 REPAIRED — the row's REACH, stated exactly:** the 3-i assertion pins **the production constant's VALUE** and **not** that any render still consumes it. `ABSENT_CONTROLLER_LABEL` and `_FINGERPRINT` are `pub`, so **no dead-code diagnostic fires if a render stops consuming them**; `ABSENT_CONTROLLER_ID` is file-private, so an unused-const warning **does** catch it there — **and §7 step 9's new clippy leg is what runs that warning** (MG5 and L10 meet here). The **consumption** assertion is **`DEFERRED(phase 3-ii)`**, as is each spelling's **behavioural** assertion. The 3-i half is an **ASSERTION** over production values for the property and a **DECLARATION** for the chosen words — labelled, not conflated. **U4** |
| **V-C5** | the manabrew encode | `StackObjectDto` construction | **add** (inline module) | the encoded absent value is `ABSENT_CONTROLLER_ID`, **asserted empty**, with the §3.3 warrant recorded | **PAIRED POSITIVE:** the same stack encoding a **present** seat → `"player-<n>"` | **adjacent-spelling hostile, measured and live:** `owner_id`'s `.unwrap_or_default()` at `:3603-3605` is a `FORBIDDEN` token three lines below — the row asserts the chosen spelling names **none** of `FORBIDDEN`'s three | lands here. **U4** |
| **V-T3-LLM** | `information_fingerprint`; `seat_label`'s call site | `standing_pass_available` → `LlmDecisionMemory.last_pass_information` | **add** | the present-controller fingerprint is **byte-identical** to the pre-change string, so **no memo value moves** | the absent token cannot collide (D-ABSENT-PROPERTY, asserted over the constant) | **multi-authority hostile:** two entries on one stack, one present one absent, must not share a fingerprint; first branch reached: `last_fp == &current_fp` | lands here (**positive half**); absent-arm behavioural assertion **`DEFERRED(phase 3-ii)`**. **U4** |
| **V-C4** | — | — | `client/src/i18n/__tests__/localeParity.test.ts` stays green with **ZERO** locale edits | no new i18n key; **the absence spellings are engine-side renders, not UI strings** — which is a claim about the vocabulary, hence this row's unit | — | — | lands here. **U4** |
| **V-RC** | `UnknownController`'s payload + its `#[error]` template | `apply_resolved_stack_push` (`stack.rs:449-457`) | **update** `cr733_resolved_stack_push.rs` | the `matches!` **pattern binding** at `:249` becomes a **compile error** — `p: Option<PlayerId>` vs `p == PlayerId(99)` — repaired to `p == Some(PlayerId(99))`; and the **rendered** text is pinned, since `{0:?}` changes it | the row records that the type crosses **no serde boundary** (derives at `:1394`, mirror sweep exit 1, measured) | **PAIRED POSITIVE:** the term-1a guard at `:440-447` has already refused the push; the diagnostic is reached only after it | lands here; the `UnknownController(None)` leg **`DEFERRED(phase 3-ii)`**. **U1** |
| **V-DEST** | the bridge's deletion and its six occupancy kinds | — | the three commands below | **(a)** live-code closure returns **nothing**; **(b)** key closure returns **nothing**; **(c)** plant preservation returns **EXACTLY ONE** | **(c) is a POSITIVE criterion, so a tidy-up deletion REDS** — which is what distinguishes "the orphan keys were retired" from "a reach-guard was deleted" | each command's **paired positive measured at this base** (below) | lands here. **U1** |
| **V-MIRROR-i** | `types.ts:2309-2312` | — | §4.1's **member-keyed reverse sweep** | the sweep returns **no unnamed mirror** for any type 3-i re-types | the fence and `UnknownController` are **provably mirror-free**: the sweep over `client crates/engine-wasm` → **exit 1** | **PAIRED POSITIVE:** the sweep returns all **10** declarations at this base, `StackEntryDisplay` included. Declared failure mode: **indentation sensitivity** (`^[ \t]+`, not `^  `), with the control that its result must equal `git grep -c "controller\??:" -- client/src/adapter/types.ts` over those lines | lands here. **U1** |
| **V-CENSUS-i** | the census's in-scope edits | — | **update** the census; run it | green after 3-i's own in-scope census edits. **Every rewritten term-3 tag retains all three tokens** `term_3_head_defects` checks (`→`, `SHOW absence`, `phase 3`), measured at `:3508-3520`; **and each rewritten tag's arrow-target TYPE SPELLING is corrected** — **FOUR tags, not two** (§1.1), the three-token check being blind to all four | the two **non-falsified** arrow targets (`seat_label(PlayerId, viewer)`, `encode_player_id(PlayerId)`) are **left unchanged** — the control distinguishing a widening signature from a non-widening one | **PER-ROOT REACH-GUARD ROW (§5.1):** `every_population_member_carries_a_classification` must still clear ≥ 1 reader-key member in **`manabrew-compat/src`** and **`phase-llm/src`** after the needle deletion; first branch reached: the arm's per-root member floor. **Paired positive:** `engine/src` ≥ 15 and `phase-ai/src` ≥ 5 are untouched. **Separate row, separate warrant (N7):** every rewritten tag must still **end on the line directly above its reader line**, or the **untagged-member** arm (`:1875-1881`) reds *"no tag in window"* — **independently of the per-root floors and of A2**. **ARM-LEVEL REACH GUARD (L11): expect 14 arms to execute and 14 to pass** (`grep -c '#\[test\]'` → 14, §1.2) | lands here. The per-root row is **retracted if A2 returns green**; the tag-window row is **not**. **ATTRIBUTION NOTE (§6.2's rule, second clause):** the revert-failing assertion is about **U1's** arrow-target type spellings and the census's greenness; the per-root reach-guard sub-row depends on **U4's** placement. Attribution follows the assertion. **U1** |
| **V-NOTOTAL** | every rewritten reader line in the four walked roots | — | run `no_reader_line_totals_the_option_into_a_seat` | **both** failure classes green: no `FORBIDDEN`/identity-`map_or`/unwarranted-`expect` token in the scanned window, **and** `ChainTail.limit == None` at every rewritten site | **negative sibling:** the hoisted-`let` spelling is chosen over an inline `match` **because** a `let`'s `;` is compiler-mandatory while a struct-field trailing `,` is only conventional (§4.3.3 constraint 1) | **hostile fixture, measured and live:** `owner_id`'s `.unwrap_or_default(),` three lines below the manabrew site — a missed boundary drags it into `scanned` and reds **for the wrong reason**. First branch reached: `expression_end`'s `',' \| ';' if depth == 0`. **AND the literal hostile:** the scenario window's `"by P{}"`, which `expression_end` is blind to — audited balanced in §4.3.3 and measured directly by §5.2's probe | lands here. **§5.2's probe (two destinations, scenario included) is this row's settler; A1 and A2 labelled UNMEASURED with their contingencies.** **ATTRIBUTION NOTE:** the assertion is about **U1's hoist shape**; the instrument also sweeps the windows containing **U4's** absent arms. Attribution follows the assertion. **U1** |
| **V-PROSE-i** | the §(c) carried item + the bridge's prose referents | — | **update** the census's module doc and `game_state.rs`'s rustdocs | **census `:441-446` is RELOCATED, not closed** (§4.5), restated **as a concept** per E7 — line coordinate and quotation both dropped; `game_state.rs:22026`'s dangling `(above)` corrected; `:22043`'s `E0308` measurement **relocated, not deleted**; the three name-free `term-3 bridge` referents restated | **the repair is reformulation, never substitution** — E7 (**user-authorized**, §0.1): *"Substitution resets the clock."* **Negative:** the census coordinate is **unarmed** (`line_keyed_entries()` holds none of it, measured), so nothing reds if this row is skipped — which is exactly why it is a row | **PAIRED POSITIVE for the sweep instrument:** `git grep -n "derived_views.rs:" -- crates client` returns **exactly one** hit at this base, so the instrument fires and the population is closed at one | lands here. **U1** |
| **V-C3** | — | — | **none added** | measured by **reading**, as the charter prescribes: `client/src/hooks/useSeatColor.ts:18-22` — `getSeatColor(playerId: PlayerId \| null \| undefined, …)` opens `if (playerId == null) return NEUTRAL;`. **The scope does not extend by the hook** | — | — | lands here, **satisfied**. **U1** |
| **V-R2F** | — | — | — | — | — | — | **`DEFERRED(phase 3-ii)`** — untestable here: `StackEntry.controller` is required `PlayerId`, so `Partial<StackEntry>` yields `PlayerId \| undefined`, **never `null`**; and with `StackEntry.tsx:210`'s `??` left as-is the assertion would **FAIL**, not pass vacuously |
| **V-R2** | — | — | — | — | — | — | **`DEFERRED(phase 3-ii)`** — structurally impossible here (no controllerless entry exists) |
| the ~20 remaining row ids | — | — | — | — | — | — | each attributed to **ONE** landing phase, not a disjunction. **`DEFERRED(phase 3-ii)`**: V-C2/V-C2-TEST, V-C6, V-C7, V-RT1/2/3, V-TR1/2/3, V-608, V-DM, V-PUSH (mechanism), V-MIRROR-ii, V-CENSUS-ii, V-PROSE-ii. **`DEFERRED(phase 3-iii)`**: V-R1, V-R1F, V-1a, V-1b-A, V-1b-B, V-2-BN, V-2-RH, V-RIDER-Q, V-RIDER-N, V-5K, V-5P-a/b/c, V-6-DISP, V-6-SET, V-WA, V-E, V-CENSUS-iii. **`DEFERRED(phase 4)`**: D-FENCE-ADMIT's **enforcing** restore gate |

**Rows landing in 3-i: 15 — V-C1-DISP, V-C1-FENCE, V-FENCE-ADMIT, V-SERDE-SHAPE, V-ABSENT-SPELL,
V-C5, V-T3-LLM, V-C4, V-RC, V-DEST, V-MIRROR-i, V-CENSUS-i, V-NOTOTAL, V-PROSE-i, V-C3 — of which
7 are U1's, 2 U2's, 2 U3's and 4 U4's.** The count reconciles with §6.2 by construction, and **the
move from 14 to 15 is V-C1's SPLIT, not an added assertion.**

#### **L8 REPAIRED — what 3-i's handoff to 3-ii carries on D-FENCE-ADMIT, and what 3-ii must WRITE**

Revision 1 said *"under route (i) **both of V-RT3's legs are dischargeable as written**."* **That
overstates, and it plants a vacuous pass one phase ahead — round 2's L8, adopted in full.** Stated
correctly:

- **V-RT3 leg (a)** — *"the fence round-trips in both shapes"* — **is dischargeable as written** at
  3-ii: `null` is the legitimate controllerless capture's own encoding and round-trips; a present
  seat round-trips as the bare literal.
- **V-RT3 leg (b)** — *"a forged payload omitting `controller` does not compare equal to a
  legitimately captured controllerless fence"* — **is NOT executable as the comparison its prose
  names.** Under (γ) the forgery **never decodes**, so there is no decoded value to compare against
  the legitimate capture. **3-ii must discharge leg (b) by SUBSTITUTING A REFUSAL ASSERTION FOR THE
  COMPARISON**: assert that the forged payload is **refused at decode**, and that the legitimate
  controllerless capture **does** round-trip — which is strictly stronger than the comparison, since
  a value that never exists cannot compare equal to anything.
- **If 3-ii writes the comparison form instead, it passes VACUOUSLY** — a `from_value(..).ok()` that
  is `None`, compared against nothing, or an `assert_ne!` on two values one of which was never
  constructed. **That is the trap this paragraph exists to close**, and it is the same family as this
  run's `ok. 0 passed; 2780 filtered out`.
- **(γ) remains the only branch that does not FALSIFY leg (b)** — under (α) the forgery decodes to
  `None` and compares **EQUAL**; under (β) it is **byte-identical**. So §4.1's lead ground is
  untouched; only the handoff's wording is.

**3-ii inherits a discriminator and a REWRITE OBLIGATION ON ONE LEG'S FORM, not a posture to
reverse.** This sentence is the one a 3-ii planner must read.

#### V-DEST's three commands, each re-run at this base

```sh
# (a) LIVE-CODE CLOSURE — must return NOTHING after 3-i.
git grep -c "controller_for_unwidened_representation" -- crates client \
  ':(exclude)crates/engine/tests'
#   PAIRED POSITIVE at ce362596: 7 rows / 12 occurrences —
#   derived_views 1  scenario 1  stack 1  game_state 6
#   manabrew-compat/src/lib.rs 1  game_decision 1  render/game 1
#   (12 + the census's 4 = CMD-16's 16; the two figures reconcile, asked as totals)

# (b) KEY CLOSURE — must return NOTHING after 3-i. Keyed on the enclosing
#     constants BY SYMBOL, never by line.
awk '/^const READER_NEEDLES|^const EXEMPT_DEFINING_MODULE/,/^];|^\];/' \
  crates/engine/tests/integration/stack_entry_controller_classification_census.rs \
  | grep -n "controller_for_unwidened_representation"
#   PAIRED POSITIVE at this base: two hits, one per constant.

# (c) PLANT PRESERVATION — must return EXACTLY ONE. A POSITIVE criterion, so a
#     tidy-up deletion REDS.
git grep -c "controller_for_unwidened_representation" -- \
  crates/engine/tests/integration/stack_entry_controller_classification_census.rs
#   expected after 3-i: 1   (the plant)        at this base: 4
```

#### The bridge's six occupancy kinds, adjudicated explicitly rather than by a count

**The sorting principle, not a list: a bridge occupancy is 3-i's to EDIT iff it is a key or a claim
applied to the live codebase** — a dead name in it is an orphan with no possible occupancy, or a
statement whose referent the deletion removes. **It is 3-i's to LEAVE iff it is a synthetic plant
fixture** — a `code()` string that is *input to an instrument*, which never asserted the named
function exists.

| occupancy (keyed by symbol/content) | kind | act | warrant |
|---|---|---|---|
| census `READER_NEEDLES`' `".controller_for_unwidened_representation("` member | live-codebase **key** | **delete the needle** | M-A: after the deletion it is an orphan key matching a name that cannot exist. **Unforced, re-measured:** every `READER_NEEDLES` iteration runs over synthetic `code()` fixtures, so no arm asserts a per-needle *live* occupancy. **§5.1 is the constraint this deletion imposes** |
| census `EXEMPT_DEFINING_MODULE`'s `controller_for_unwidened_representation` entry | live-codebase **key** | **delete the entry** | M10: an exemption naming a dead enclosing function classifies no site, because there is no site. Unforced |
| the census module roster naming the four exempt bodies (`:84-86`) | live-codebase **claim** | **drop one roster name; restate the companion count as the IDENTITY the census says it wanted** | The claim is a **set equation** and 3-i shrinks **both** sides by one — the bridge's body is literally `self.controller` (`:21974`, receiver `self`, admitted by `defining_module_occurrences`), so deleting the function removes one admitted hit and deleting the exempt entry removes the matching body. **The equation still balances; what goes stale is the parenthetical roster and the companion count** (`:80-81`: *"24 hits … `self` ×4"* → 23 and `self` ×3). The census **predicted this exact drift** at `:87-89`. **Reformulate, do not refresh** |
| `game_state.rs:22026` — *"**NOT `controller_for_unwidened_representation`** (above), whose rustdoc declares its own caller set and its own deletion … The two rustdocs cross-reference so neither reads as the other's overflow"* | live-codebase **claim, in PRODUCTION** | **CORRECT the dangling half** | The sentence states its own ground as a **mutual** cross-reference; 3-i breaks the mutuality and leaves `(above)` false **in production for a whole sub-phase** |
| `game_state.rs:22043` — *"the same force `controller_for_unwidened_representation` records as 'MEASURED: `E0308`'"* | live-codebase **claim, in PRODUCTION** | **RELOCATE the measurement, do not delete it — by INLINING it** | M9's device. **My decision, which the charter requires 3-i to state:** `:22026` is **corrected** and `:22043` is **relocated in place** — the citation to a deleted sibling is replaced by the measurement stated in its own terms (*the field's widening makes a `-> PlayerId` body fail to type-check; measured `E0308`*), because both sentences sit in the **instrument reader's** rustdoc, which **3-ii deletes entire**, so relocating *into* that rustdoc would be a no-op. Neither is consumed in silence |
| the census plant whose assertion message is *"the bridge's own name is not a field-token access"* | synthetic **plant fixture** | **DELIBERATELY LEFT** | Three grounds, re-measured. (a) Its argument is `code("        self.controller_for_unwidened_representation()\n")` — a string handed **to** `defining_module_occurrences`, not a reference to a live item. (b) The hazard survives: it proves the defining-module key does not mistake a longer `controller*` identifier for the `.controller` field token, and **`controller_for_unwidened_instrument` still exists in 3-i** — **and U4's three new `ABSENT_CONTROLLER_*` constants are exactly that hazard class, so the plant is now load-bearing for this plan's own additions.** (c) Existing art two assertions above plants `victim_object.controller = PlayerId(0)`, which names no live site either. **Deleting it removes a reach-guard for no gain, and V-DEST (c) reds on it** |

#### Interim verification for the deferred rows

**Structural, and the claim is the true one (M-B):** green tree; **the existing suites pass unchanged
in verdict after 3-i's own in-scope census edits land** — not *"unchanged in verdict"* simpliciter,
which the seam probe refuted by redding **4 census arms** out of `28779 / 6 / 19` (**6 = 2 known
card-data + 4 census**, labelled borrowed at this point of use per §5.4). The work is in bounds, so
the repair is to the claim. **Every new `None` arm carries an in-code `DEFERRED(phase 3-ii)`
statement** naming the landing phase, in the form the bridge's own rustdoc already uses — **no
`expect`, no `unwrap`, no `unwrap_or`.**

### 6.11 Identity / Provenance Contract

The one binding in 3-i is the fence's, and it is an **identity proof** — so this section is
load-bearing rather than formal.

| element | value |
|---|---|
| source phrase / rules concept | *"the same entry authorized when a resolution session began"* — the fence's own rustdoc (`game_state.rs:21340-21343`), which cites **CR 400.7 / CR 113.7a** for **entry-locality** |
| selected authority type + id/value | `StackEntry` → its by-default controller, `Option<PlayerId>`, sourced **only** from `by_default_controller()`. **CR 112.2** |
| binding time | `StackResolutionEntryFence::capture(entry)`, at session start |
| live vs snapshotted | **SNAPSHOTTED, and that is the point.** *"It reads only data stored on the entry; in particular it never rebinds a departed source through the live object map."* 3-i re-points the capture at the total accessor and changes **neither** the snapshot semantics **nor** `capture`'s signature |
| storage location | `StackResolutionEntryFence.controller`, inside `StackResolutionSession.entries` (`:21571`), persisted through `PersistedGameState` via `GameState.stack_resolution_session` (`:23779-23781`, `#[serde(default, skip_serializing_if = "Option::is_none")]`, **no rename** — so the wire key is the field name, which is what makes MG2's navigated removal addressable) |
| consuming function | `matches_captured_entry` — measured: `self == &Self::capture(entry)` (`:21545-21547`), a whole-struct **derived `PartialEq`** (`:21348`) |
| invalidation / expiration | none; the fence is compared, never refreshed |
| **the wire encoding of absence, and why it is a decision rather than a default** | **`"controller": null`** — no `skip_serializing_if`, which is (β)'s rejection stated as a positive choice. `null` is the **legitimate producer's** encoding and an omitted key is the **forgery's**, so the two classes are distinguishable on the wire. This is the whole of D-FENCE-ADMIT (U3) |
| **the multi-authority hostile fixture that proves the binding** | **V-FENCE-ADMIT.** Three authorities on one surface: (1) `serde_derive`'s generated field handling, which for a field carrying `deserialize_with` and no `default` emits a **direct `missing_field`**; (2) the **custom** `Deserialize`, which normalizes **pins only** and so refuses nothing about `controller`; (3) **the derived `PartialEq`** in `matches_captured_entry`. The fixture asserts the well-formed round-trip **first** as the paired positive; asserts `None` emits `Value::Null` through `.get()`; asserts `"controller": null` decodes to `None` and round-trips; and asserts the missing key is **refused through two vehicles with a differential** (§6.10 leg (a)) rather than through an error token that 33 fields share |

**Why the derived `PartialEq` is not a sufficient guard, which is (γ)'s point — and the claim is
NARROWER than revision 0's.** Under (α)/(β) a forged `None` merely *fails to compare equal* to a
`Some` capture — true in 3-i, where `capture` sources from a total accessor and **no legitimately
captured fence can hold `None`**. **In 3-ii `StackEntry.controller` widens and `capture` can produce
`None`**, at which point a payload *omitting* `controller` **compares EQUAL** to a legitimately
controllerless capture under (α), and is **byte-identical** to it under (β). **(γ)-as-defined
forecloses that while leaving the legitimate capture's own round-trip intact.**

> **MG6 REPAIRED — THE ADMISSION'S WARRANT, STATED WITHOUT A CR NUMBER.** The paragraph above **is**
> the admission's warrant: the **whole-struct derived `PartialEq` at `:21348`** plus **V-RT3's second
> leg**. **No CR rule states it, and none is cited for it.** CR 400.7 licenses the fence's
> **entry-locality** — which is how the fence's own rustdoc uses it — and says nothing about what a
> decoder should admit. Attaching it to a conclusion about wire payloads is the same defect §6.11
> correctly avoids for the replacement citations below (*"not a rule the CR states"*), and CLAUDE.md
> bears directly: *"Do not annotate boilerplate, serialization, or plumbing — only code that
> implements a game rule."* **The split is executable in §7 step 3.2's prescribed rustdoc.**

**CR annotations to be written — every one grep-verified by me as number + quoted sentence in THIS
worktree's copy (md5 `89cb0227aa6a4e0b2510e3b4c4e45cb2`) before being written.** Line coordinates are
**not** carried: the file is gitignored and **differs per worktree**. Lettered sub-rules carry **no
trailing period**, so a `^<n>\.` anchor silently returns nothing — every lettered rule below was
anchored without it.

| CR | quoted sentence, verbatim from this worktree's copy | annotates |
|---|---|---|
| **112.2** | *"A spell's controller is, by default, the player who put it on the stack. Every spell has a controller."* | the accessor's meaning at every destination; the fence's captured value |
| **113.8** | *"The controller of an activated ability on the stack is the player who activated it. The controller of a triggered ability on the stack (other than a delayed triggered ability) is the player who controlled the ability's source when it triggered, or, if it had no controller, the player who owned the ability's source when it triggered."* | the other CR class of stack entry that **does** have a controller — the positive half of the scope argument below |
| **109.1** | *"An object is an ability on the stack, a card, a copy of a card, a token, a spell, a permanent, or an emblem."* | **why absence is representable at all** — combat damage is **not in the enumeration** |
| **510.1** | *"This turn-based action doesn't use the stack."* | **why absence is representable at all** — the engine's combat-damage stack entry projects a turn-based action the CR says does not use the stack |
| **400.7** | *"An object that moves from one zone to another becomes a new object with no memory of, or relation to, its previous existence."* | **the fence's ENTRY-LOCALITY ONLY** (MG6). Carried where the fence's own rustdoc already cites it (`:21340-21343`, alongside **113.7a**). **NOT the decode admission** — that is warranted by the derived `PartialEq` + V-RT3, with no CR number |
| **613.1b** | *"Layer 2: Control-changing effects are applied."* | `StackEntryDisplay.controller`'s existing rustdoc, carried |
| **113.8** (closing sentence, carried) | *"To determine the controller of a delayed triggered ability, see rules 603.7d–f."* | carried where the existing rustdocs cite it; **E1's ASCII-hyphen mandate applies** (below) |

#### CR 109.4's annotating claim remains DROPPED, and the rule that licenses absence is cited instead

**Round 1's finding stays adopted in full.** `CR 109.4`'s first sentence — *"Only objects on the stack
or on the battlefield have a controller"* — **says stack objects DO have a controller.** Read
literally it states the contrary of what revision 0 annotated it for, and its second sentence
licenses absence only for objects **off** the stack, which is not this destination. **The annotating
claim is removed; 109.4 is cited nowhere in this plan's prescriptions.**

**The replacement is a positive argument from four verified rules, and it is an argument about the
engine's representation rather than a CR licence:**

> The CR assigns a controller to every **spell** (112.2) and to every **ability on the stack**
> (113.8), and **109.1** enumerates what an object is — *"an ability on the stack, a card, a copy of a
> card, a token, a spell, a permanent, or an emblem"* — a list **combat damage is not in**. **510.1**
> states that combat damage's assignment *"doesn't use the stack"* at all. So the engine's
> combat-damage stack entry is an **engine-internal sequencing projection**, not a CR object on the
> stack, and it therefore has **no CR-assigned controller** — which is what makes absence
> representable. **The representation's absence is a property of the engine's projection, not a rule
> the CR states.** That is the honest attribution and it is what the annotations will say.

**One disclosure that does NOT rescue 109.4, carried from revision 1 and re-confirmed by round 2.**
In **this worktree's** copy 109.4's own sentence says *"There are **six** exceptions to this rule"*
while the file enumerates **seven** — `109.4a` mana abilities, `109.4b` waiting triggered abilities,
`109.4c` emblems, `109.4d` planes/phenomena, `109.4e` vanguard, `109.4f` schemes, **`109.4g`
Conspiracy Draft conspiracies**. Round 1 read a–f and stopped at the rule's own figure; **revision 1
read all seven and round 2 independently read all seven**, each confirming that **every** exception
names a thing that **has** a controller despite not being on the stack or battlefield — i.e. they run
in the **opposite** direction from absence. **Labelled BORROWED in §5.4: I did not read them a third
time, and nothing in my prescriptions turns on 109.4.** **Rules copies are gitignored and differ per
worktree, so this is reported as a measurement of those copies, not as a fact about the CR** — and
**a rule's own stated count can be wrong**, which is why lettered sub-rules are swept to exhaustion
rather than to the rule's figure.

**E1 compliance:** `grep -oE "603\.7[a-z]*[–-][a-z]" docs/MagicCompRules.txt | sort | uniq -c` → **6
occurrences, all `603.7d–f`, and no other 603.7 range.** So **every new citation is spelled
`CR 603.7d-f` with the ASCII hyphen**, and the standing rule covers **both** the hyphen and the
en-dash forms. **A verified-rule-*exists* check is not a verified-*citation* check, and a verified
citation is not a verified USE** — round 1's MG5 was the second distinction, **MG6 is the third**,
and both are why every number above was checked as number **+ sentence** and every *use* is checked
against what the sentence licenses.

---

## §7. STEP 5 — THE STEP-BY-STEP IMPLEMENTATION PLAN

**Standing rules for every step.** Coordinates are carried by **symbol + enclosing function**; line
numbers are **anchors to find, not addresses to trust**, and the executor **re-reads each file at its
own base before editing** (M8). `game_state.rs` is shared with 3-ii and 3-iii and the edits are
disjoint by region. **Never revert, overwrite or remove a change you did not make; never `git stash`
(the stack is shared across worktrees and another session may pop it); never `git
checkout`/`restore`/`reset` a file you did not modify; never `Write` a whole file where a targeted
`Edit` would do.** `cargo fmt --all` is the one command run directly. **Do not touch PRs #8896,
#8899, #8911, #8901 or their worktrees.**

### Order, and why it is this order

The ordering is the one the bridge's own declaration describes — **destinations → bridge deletion →
(the field, in 3-ii)** — because the rustdoc conditions deletion on *"once the last destination has
widened."* Within that, the order is **§6.2's dependency edges made executable**: **U1 before U2,
U3 and U4** (none of the three has a subject until the declared type is `Option`-shaped), **U4's
constants before U4's four consumers** (they import them), and **every census edit last**, so the
executor runs the census once against a settled tree.

---

**Step 1 — `crates/engine/src/types/resolved_commands.rs`: the diagnostic payload. [U1]**
Widen `ResolvedStackPushReplayInvariantError::UnknownController`'s payload from `PlayerId` to
`Option<PlayerId>`, keyed **by variant name** (Note 4: the charter's `:1403-1404` is wrong; `:1400`
is the `#[error]`, `:1401` the variant, `:1402-1403` is `TriggerFiringShapeMismatch`). **Leave the
`#[error("stack-push command references an unknown controller {0:?}")]` template exactly as
written** and record in the commit message that 3-i **adopts the derived `{0:?}` render** (§4.4): it
shows `None` on the absent arm and `Some(PlayerId(n))` on the present one, satisfying the site's own
requirement to SHOW absence on both arms. Add no `Display` impl, no serde attribute, no sibling
variant.

**Step 2 — `crates/engine/src/game/derived_views.rs`: the display field [U1], its serde shape [U2], and the projection collapse [U1].**

1. **[U1]** Widen `StackEntryDisplay.controller` to `Option<PlayerId>`.
2. **[U2]** Change its attribute from the struct's **only bare `#[serde(default)]`** (bare-`default`
   population: **1**, and it is this one) to
   `#[serde(default, skip_serializing_if = "Option::is_none")]` (§4.2; the convention is **6 of 6
   over the struct's 6 `Option`-BEARING fields** — CMD-OPT).
3. **[U2]** Update the field's rustdoc to state that the field is optional **because the engine can
   answer *no controller***, and to record that `default` is retained **for consistency with the
   struct's five plain `Option<T>` siblings rather than for back-compat** — **the population named**,
   per N6, and the warrant is the one `first_token_creation_each_turn_…`'s rustdoc already states for
   the same situation.
   **Adjacent item, measured and explicitly DECLINED with its reason:** that rustdoc also says the
   value is *"as `stack::stack_object_controller` derives it"*, while the projection actually goes
   through `announcement_window_controller` — a **pre-existing** looseness 3-i does **not** falsify
   (the sentence names no type). Out of span; recorded so it is a decision and not an omission, and
   so the next sweep does not attribute it to 3-i.
4. **[U1] Collapse the projection.** Replace the whole `match` at `stack_entry_detail`'s `controller`
   field-init — the block the charter keys as `:2801-2823`, confirmed to run from the first term-3
   tag to the `None =>` arm — with the single field-init
   `controller: announcement_window_controller(state, entry),`. This removes: the bridge call, the
   `Some(c) => c` arm, the `None` arm, and **both** term-3 tags.
   **`announcement_window_controller`'s body is unchanged.**
5. **[U1] Keep exactly ONE term-3 tag**, ending on the line **directly above** the surviving
   field-init (the tag-window rule, census `:1328-1330`), with its arrow target **corrected** to
   `→ StackEntryDisplay.controller: Option<PlayerId>`, its `SHOW absence` token intact, and its phase
   token tensed to `widened in phase 3-i`. **The tag is required, not optional:** the surviving line
   names the reader needle `announcement_window_controller(`, so it is a reader-key member and the
   untagged-member arm (`:1875-1881`) reds *"no tag in window"* without one. **This warrant does not
   depend on A2** (N7).
6. **Relocate the site-specific clippy measurement** (§4.5) into `announcement_window_controller`'s
   surviving `CTRL read 6` comment block — the sentence that the lint's own `help:` suggests
   `unwrap_or_else`, the one spelling the vocabulary forbids by name, so the compiler-blessed "fix"
   is a vocabulary violation. Relocation target reasoned: that function's body holds the file's
   **surviving** `map_or_else` (`:2865`). Do **not** duplicate the general clippy fact, already
   preserved independently in the census's `has_identity_map_arm` rustdoc (`:2479-2486`).
   **Do not restate this measurement as a clippy VERIFICATION** — it covers the arms' shape only
   (§4.5's closing note), and step 9's clippy leg is what verifies the rewrite.
7. **Forced inline-test repair:** the `StackEntryDisplay { … controller: PlayerId(0) }` literal in
   the inline module (`stack_entry_display_selected_modes_are_wire_compatible_and_cloneable`) →
   `controller: Some(PlayerId(0))`. **Change nothing else in that test** — its key-absence
   assertions are unaffected (`Some(_)` still emits the key).
   **Measured negatives, recorded so they are not re-discovered:** the two
   `serde_json::from_value::<StackEntryDisplay>` legs in this file are **unforced** (one decodes a
   row serialized from a live projection; the other decodes
   `{"source_name":"Spell","kind_label":"Spell"}`, which has no `controller` key and passes under
   every branch — **and is V-SERDE-SHAPE's decode reach-guard, already in the tree**).

**Step 3 — `crates/engine/src/types/game_state.rs`: the fence [U1], U3's admission, U4's vocabulary, and the bridge's deletion [U1].**

1. **[U1] Widen `StackResolutionEntryFence.controller` to `Option<PlayerId>`** (U3's attribute in
   sub-step 2 has no subject until this lands — §6.2's U1 → U3 edge).
2. **[U3] D-FENCE-ADMIT, route (i) — the charter's (γ) as defined. Two edits, both at the FIELD, and
   NOTHING is added to the delegating `impl Deserialize`.**
   ```rust
   /// Deserializes the fence's captured controller as a REQUIRED `Option<PlayerId>`:
   /// `null` is the legal CONTROLLERLESS state (first producible in phase 3-ii), a seat
   /// number is the controlled one, and an ABSENT field is a hard error.
   ///
   /// WHY THE MISSING KEY IS REFUSED — and this is NOT a CR rule. `matches_captured_entry`
   /// is `self == &Self::capture(entry)` under a whole-struct DERIVED `PartialEq`, so from
   /// phase 3-ii onward — when `capture` can produce `None` — a payload that OMITS the
   /// controller would compare EQUAL to a legitimately controllerless capture. Refusing the
   /// omitted key keeps the forgeable class out and admits only the class the legitimate
   /// producer emits. The chartered 3-ii row V-RT3 is the assertion that depends on it.
   /// (CR 400.7 is cited on the STRUCT above, for this fence's entry-locality; it says
   /// nothing about what a decoder admits, and is deliberately not cited here.)
   ///
   /// MECHANISM, and it is the one this file already uses for the identical semantic on
   /// the same restore path: see `deserialize_required_chosen_tappers` — dropping
   /// `#[serde(default)]` does NOT make an `Option` field required, because `serde_derive`
   /// routes a missing field through `serde::__private::de::missing_field`, whose
   /// deserializer answers `deserialize_option` with `visit_none`. Once a field carries a
   /// `deserialize_with`, `serde_derive` emits a direct `Error::missing_field` instead.
   /// A field-level `deserialize_with` composes with this struct's `#[serde(remote =
   /// "Self")]`: MEASURED in-repo at `types/format.rs`, where `FormatConfig` carries the
   /// same container attribute and a field-level `deserialize_with` on
   /// `range_of_influence`.
   /// D-FENCE-ADMIT branch (γ): the MISSING-key admission is PRESERVED; the `null`
   /// admission widens, and that is the sub-phase's one stated decode widening. The
   /// enforcing restore-admission gate is DEFERRED(phase 4).
   fn deserialize_fence_controller<'de, D>(deserializer: D) -> Result<Option<PlayerId>, D::Error>
   where
       D: Deserializer<'de>,
   {
       Option::<PlayerId>::deserialize(deserializer)
   }
   ```
   and on the field itself:
   ```rust
   #[serde(deserialize_with = "deserialize_fence_controller")]
   pub controller: Option<PlayerId>,
   ```
   > **FOUR EXECUTABLE CONSTRAINTS, each measured. Constraint (a) is EXTENDED in revision 2 per
   > round 2's low note 9.**
   >
   > **(a) Add NO `#[serde(default)]` — at the FIELD *or* at the CONTAINER.** A field-level `default`
   > would re-admit the missing key directly. **A CONTAINER-level `#[serde(default)]` on
   > `StackResolutionEntryFence` would do the same thing silently**, by routing every missing field
   > to `Default::default()` — which for `Option<PlayerId>` is `None` — **restoring (α) with the
   > `deserialize_with` attribute still in place and still looking correct.** Measured: the struct's
   > only container attribute is `#[serde(remote = "Self")]` (`:21349`, derive `:21348`), and of its
   > **7** fields only `target_pins` (`:21359`) and `legacy_selected_target_incarnations` (`:21364`)
   > carry field attributes. **This is the one revert of this decision that is neither a compile
   > error nor caught by constraints (b)/(c)/(d)** — and this file's fence region is also edited by
   > **3-ii and 3-iii**, so the constraint is written here for their executors as much as for this
   > one. **It is free and it runs in the dangerous direction.**
   > **(b) Add NO `skip_serializing_if`** — `None` must serialize as `"controller": null`, because
   > that is the discriminator (and because the in-repo precedent's own test message says a
   > `skip_serializing_if` *"would re-emit the … omitted shape this break exists to reject"*).
   > **(c) DO NOT RENAME the pre-existing `let mut fence = …` binding** in the custom `Deserialize`:
   > its final `_`-segment must **not** be `entry`, `top`, `stack_entry` or `self`, or it joins the
   > census's defining-module key inside a non-exempt `fn deserialize`, where **a tag cannot rescue a
   > member** (A3, MEASURED — §4.1).
   > **(d) Do NOT add an `EXEMPT_DEFINING_MODULE` entry to work around (c)** — that would falsify
   > that roster's own stated identity rule (census `:789-792`, `:1325-1330`), which is
   > §12-out-of-bounds.
   >
   > **A6 IS MEASURED, SO THERE IS NO FALLBACK LADDER HERE** (MG3). The composition of a field-level
   > `deserialize_with` with `#[serde(remote = "Self")]` is in-repo art at
   > `crates/engine/src/types/format.rs` (`:593` container, `:609` field, helper `:555`, architecture
   > rustdoc from `:676`), on a struct with this fence's own delegate-then-validate shape (§3.5), and
   > the missing-field branch is separately pinned on `chosen_tappers` (§3.4). **Revision 1's costed
   > 7-field wire shadow struct with `Option<Option<PlayerId>>` and its field-drift hazard is DROPPED
   > — do not budget for it.** If the composition nevertheless fails, **the failure is a COMPILE
   > ERROR at this step, never a silent admission**, and the single named fallback is **route (ii)**
   > with its cost stated in §4.1's case-against — not a shadow struct.
3. **[U4] Declare the absence vocabulary, beside `by_default_controller`:**
   ```rust
   /// The absence word every HUMAN-FACING render of a stack entry's controller uses, so the
   /// two renders (`game::scenario`'s snapshot description and `phase-llm`'s seat label)
   /// share one word structurally rather than by coincidence.
   ///
   /// D-ABSENT-PROPERTY: not an element of `u8::to_string()`'s image (exactly `"0"`–`"255"`),
   /// witnessed by any non-ASCII-digit character it carries.
   pub const ABSENT_CONTROLLER_LABEL: &str = "no controller";

   /// The absence token for the `:`-delimited LLM decision FINGERPRINT, deliberately NOT
   /// `ABSENT_CONTROLLER_LABEL`: a memo-key VALUE must carry no space and no `:` delimiter,
   /// and `""` would render an empty `:ctrl=` field — the shape most likely to collide if the
   /// fingerprint ever gains or loses a delimited field.
   ///
   /// D-ABSENT-PROPERTY: as above.
   pub const ABSENT_CONTROLLER_FINGERPRINT: &str = "none";
   ```
   **Census-inert, asked rather than assumed (§5.3):** neither carries a `.controller` field token,
   so neither joins a defining-module-key population.
4. **[U1] Re-point `capture`** from `entry.controller_for_unwidened_representation()` to
   `entry.by_default_controller()`. `capture`'s **signature does not change**, so none of its **24**
   call sites is forced (`engine.rs:11883` is **production**, not test — R2-B).
5. **[U1] Correct the fence's term-3 tag**, keyed by content (the tag whose arrow target names
   `StackResolutionEntryFence.controller`, immediately above the `controller:` field-init in
   `capture`'s `Self { … }`): arrow target → `: Option<PlayerId>`, `SHOW absence` intact, phase token
   tensed. **Note 3's measured coordinates:** the tag is `:21502-21504`, the `PlayerId` token is on
   `:21503`, and the charter's `:21501-21502` window excludes its own subject.
6. **[U1] Delete the bridge** — `pub fn controller_for_unwidened_representation(&self) -> PlayerId
   { self.controller }` and its entire rustdoc. **Do not touch
   `controller_for_unwidened_instrument`**, which is 3-ii's (§2).
7. **[U1] Correct the two rustdoc cross-references in the instrument reader's rustdoc**, by §6.10's
   decision: **correct** the dangling `(above)` half, and **relocate in place** the `E0308` citation
   by inlining the measurement in its own terms. State in the commit message which was corrected and
   which was relocated — neither is consumed in silence. **Do not delete the instrument reader's
   rustdoc**; 3-ii deletes it entire, and these two edits must be **sequenced** with that deletion,
   not merged into it (§9/M6).
8. **[U1] Restate the three name-free `term-3 bridge` referents**, keyed by content: the rustdoc of
   the inline test asserting that *"The term-3 bridge is total over the pre-change field and carries
   the same value the accessor wraps"*, and the two term-3 tags whose arrow targets read
   `→ the term-3 bridge's own return` and `→ the term-3 bridge`.
9. **[U1] Both inline-test callers are re-expressed, not silently dropped:**
   - `the_representation_bridge_carries_the_same_value_the_accessor_wraps` — its **entire subject is
     the bridge**; once the bridge is gone there is nothing to compare. **Delete the test with its
     rustdoc**, which is what the rustdoc's own `DEFERRED(phase 3): this function's DELETION`
     declares. Test content; adds no path.
   - `replace_controller_is_the_only_write_path_and_is_value_identical` — delete **only** its final
     term-3 tag + `assert_eq!(e.controller_for_unwidened_representation(), THEIRS);`, which is
     **redundant with the `assert_eq!(e.by_default_controller(), Some(THEIRS));` directly above it.**
     The test keeps its subject and its assertion. **PRESERVE its `CTRL write
     kind-warranted-write` tag** — the census's write-key arm takes its verdict from
     `writer_member_defect`, which reds `NoClassification` for an untagged member and
     `NotTheAdmissibleClassification` for a tag lacking that exact string.
10. **[U1] Forced inline-test repair:** `:47676`'s `assert_eq!(fence.controller, PlayerId(0));` →
    `Some(PlayerId(0))` — the fence's **only** widened-member read (measured, exactly one line).
11. **[U3] Add V-FENCE-ADMIT** to this file's inline fence module. **MG2 REPAIRED: the VEHICLES ARE
    NAMED, and the missing-key leg's discriminating power is a DIFFERENTIAL rather than an error
    token.** Legs, **in this order** (the order is the borrowed test's own discipline at
    `:46527-46618`):

    1. **REACH GUARD, FIRST.** Keep `:47770-47772`'s existing well-formed round-trip asserted
       unchanged: `let resaved: StackResolutionEntryFence = from_value(to_value(&fence))` +
       `assert_eq!(resaved, captured)`. **Without it, "refuses the missing key" would also be
       satisfied by a fixture that fails to deserialize for some unrelated reason.**
    2. **SERIALIZE-SIDE `null`, with the borrowed vacuity guard.** Assert a `None`-controller fence
       emits `Value::Null` for `controller`, read through
       `.as_object().expect("the fence is a JSON object").get("controller")` and
       **never `Value` indexing** — *indexing a MISSING key also yields `Value::Null`, which would
       make this probe vacuous against exactly the `skip_serializing_if` (β) would add.* (A `None`
       fence is constructed directly in the test; `capture` cannot produce one until 3-ii.)
    3. **`"controller": null` DECODES to `None` and ROUND-TRIPS** — leg (b) of the decision.
    4. **MISSING KEY IS REFUSED — two vehicles, each doing what the other cannot.**

       **(4a) THE PRODUCTION VEHICLE — `PersistedGameState`'s untrusted arm, which is the surface
       §4.1 ground 6 makes the justification for the whole decision, and which skill check 9
       requires for a stack-path change.** Fixture art is **in this file**: `:49770-49779` builds a
       `GameState` with
       `state.stack_resolution_session = Some(StackResolutionSession { entries:
       vec![StackResolutionEntryFence::capture(&entry)], cursor: 0, representatives: …,
       verified_pass_representatives: BTreeSet::new(), budget: …, policy: …, auto_pass_overlay: … })`.
       Then:
       ```text
       let persisted = serde_json::to_value(PersistedGameState::capture(state)).unwrap();
            // :16646 is PersistedGameState::capture; :47601 is the existing to_value art
       ASSERT FIRST: from_value::<PersistedGameState>(persisted.clone()) SUCCEEDS
            // <-- THE DIFFERENTIAL'S BASELINE. This is what makes the next leg attributable.
       let mut forged = persisted;
       forged["stack_resolution_session"]["entries"][0]
           .as_object_mut().expect("the fence entry is a JSON object")
           .remove("controller");
            // the NAVIGATED removal, exactly as :46607-46611 navigates
            // ["waiting_for"]["data"]["resume"]["ManaAbility"] before removing.
            // The wire key is the field name: :23779-23781 carries
            // #[serde(default, skip_serializing_if = "Option::is_none")] with NO rename.
       from_value::<PersistedGameState>(forged).expect_err("a fence payload omitting
           `controller` must be refused on the untrusted restore arm");
       ```
       **Why this is discriminating without relying on the error text:** the **only** mutation is the
       fence's own `controller` key, and the **identical payload decoded** one assertion earlier. So
       the refusal is attributable to that key **by construction**. Add a comment saying exactly
       that, so a later editor does not "simplify" the baseline assertion away.

       **(4b) THE BARE VEHICLE — `from_value::<StackResolutionEntryFence>` with the key removed**,
       which is the form this module's three existing fence tests use (`:47753`, and the `let`s at
       `:47778`/`:47785`). Kept because it pins the **field attribute at the type level** with no
       state scaffolding, and it reds on constraint (a)'s container-`default` revert too.

       **The error-token check is kept on BOTH legs and is LABELLED non-discriminating on its own:**
       ```rust
       // SECONDARY, not the discriminator: `controller` is NOT a unique field name.
       // MEASURED: `crates/engine/src/types/` declares 33 `pub controller: PlayerId,`
       // fields and none carries a serde attribute, so all 33 are required and all yield
       // the identical "missing field `controller`" text. The DIFFERENTIAL above is what
       // identifies this field; this assertion only rules out an unrelated error SHAPE.
       assert!(err.to_string().contains("controller"), "{err}");
       ```
    5. **MULTI-AUTHORITY HOSTILE: the two existing refusal legs asserted UNCHANGED** — the ambiguous
       leg (`ambiguous.contains("legacy")`) and the forged-pin leg
       (`identity.contains("different object")`), keyed by content.

**Step 4 — `crates/engine/src/game/stack.rs`: the diagnostic's payload site. [U1]**
Replace `command.entry.controller_for_unwidened_representation()` with
`command.entry.by_default_controller()`. **No `match` and no absence spelling is owed here**, because
the payload *is* the `Option` (§4.4). **Correct the term-3 tag** (arrow target →
`UnknownController(Option<PlayerId>)`; `SHOW absence` intact; `stack.rs` spells the phase token
across a line break as `Widens in` / `phase 3`, with the substring wholly on the second line — **do
not lose it**). Keep the tag ending on the line **directly above** the reader line. **Change nothing
else in this file** — specifically, add or remove **no** call to `pending_spell_resolution_snapshot`
or `arm_on_resolution_hooks`, whose caller counts (3 and 2)
`caller_composed_5k_rosters_still_match_the_tree` asserts over this exact file (§5.3). Leave the
term-1a guard at `:440-447` untouched: measured, `.any(|player| Some(player.id) ==
command.entry.by_default_controller())` already consumes the `Option` and is already fail-closed.

**Step 5 — the four rendered-absence destinations. [U1's hoist shape + U4's words]**
At each: hoist the absence decision into a `let` immediately above the consuming expression, move the
term-3 tag so it **ends on the line directly above the new reader line**, correct the tag's tense,
**leave the two non-falsified arrow-target spellings as they are**, and give the `None` arm an
in-code `DEFERRED(phase 3-ii)` statement. **No `expect`, no `unwrap`, no `unwrap_or`, no identity
`map_or`/`map_or_else`. No new string literal in any arm.**

| file | hoisted binding | present arm (byte-identical) | absent arm |
|---|---|---|---|
| `crates/manabrew-compat/src/lib.rs` | `let controller_id = …;` **placed above the `StackObjectDto {` literal**, not inside it | `encode_player_id(seat)` | `ABSENT_CONTROLLER_ID.to_string()` — a **file-private `const ABSENT_CONTROLLER_ID: &str = "";`** declared beside `owner_id`'s warrant, carrying the B-C citation in its doc comment |
| `crates/engine/src/game/scenario.rs` | `let controller_phrase = …;` above the `StackSnapshot {` literal | `format!("by P{}", seat.0)` | `ABSENT_CONTROLLER_LABEL.to_string()` |
| `crates/phase-llm/src/render/game.rs` | `let controller_label = …;` above the `out.push_str(&format!(…))` — **renamed from revision 0's `seat`**, which shadowed the arm's own `Some(seat)` binding | `seat_label(seat, viewer)` | `ABSENT_CONTROLLER_LABEL.to_string()` |
| `crates/phase-llm/src/game_decision.rs` | `let controller_token = …;` above the `parts.push(format!(…))` | `seat.0.to_string()` | `ABSENT_CONTROLLER_FINGERPRINT.to_string()` |

**Import mechanics, measured:** `render/game.rs:15` and `game_decision.rs:13` already carry
`use engine::types::game_state::GameState;`, so each consumption is **one token added to an existing
`use` line**; `scenario.rs` is in the declaring crate and needs no import beyond the module path.
Both consuming crates depend on `phase-engine` (`crates/phase-llm/Cargo.toml`,
`crates/manabrew-compat/Cargo.toml`, both `engine = { path = "../engine", package = "phase-engine" }`).

**Present-arm byte identity is required at all four and is achievable at all four:**
`format!("{} (by P{})", name, seat.0)` ≡ `format!("{name} ({phrase})")` with
`phrase = format!("by P{}", seat.0)`; and `{}` on `u8` ≡ `{}` on `u8::to_string()` because
`ToString` is blanket-implemented through `Display`. **So no snapshot string and no
`LlmDecisionMemory` value moves** (A4).

**The manabrew placement is load-bearing twice over:** it keeps the scanned window short, and it
keeps `owner_id`'s live `.unwrap_or_default()` **out** of that window (§4.3.3 constraint 2's
hostile).

**§4.3.3 constraint 3's residue, stated as an executable rule for the next editor:** after this step
the only string literal inside any scanned window is `"by P{}"` at the scenario destination, audited
balanced and `,`/`;`-free. **No present or absent spelling added at any of these four destinations,
now or in 3-ii, may carry an unbalanced `(`/`)`/`[`/`]`/`{`/`}`** — `expression_end` is literal-blind
and that is the one fail-open direction left. **Per L12, note for whoever maintains this: constraints
1 and 3 share the depth-1 derivation, so a change that falsifies one falsifies both.**

**§5.1's constraint is satisfied at all three non-engine destinations by construction:** each `let`
places `.by_default_controller()` on a line inside its own crate root, with its term-3 tag in the
window, so `manabrew-compat/src` and `phase-llm/src` each retain a classified reader-key member after
the needle deletion.

**[U4] Add the spelling-pin assertions (V-ABSENT-SPELL, V-C5, V-T3-LLM) to each file's EXISTING
inline `#[cfg(test)]` module** (measured: one in each of the four files), asserting **the production
constants** per §6.10 — the non-digit property, `ABSENT_CONTROLLER_ID.is_empty()`, the fingerprint
token's freedom from `' '` and `':'`, and in each case the paired positive that a present controller
renders its digits. **Reading X: inline modules add no scope path**, and all four files are already
counted. **Write the row's REACH into the test's own comment (L10):** these assertions pin the
constants' **values**, not that any render still consumes them; the consumption assertion is
`DEFERRED(phase 3-ii)`.

**Step 6 — `client/src/adapter/types.ts`: the display mirror. [U1 + U2]**
**Leave `controller?: PlayerId` unchanged** — under §4.2's branch `None` serializes as an **absent
key**, which `PlayerId | undefined` already expresses correctly under `"strict": true`. **Rewrite its
rustdoc** (`:2309-2311`): the stated reason for the optionality — *"optional because
`PlayerId::default()` is a real seat rather than a sentinel, so a missing value must fall back to
`entry.controller`, not seat 0"* — becomes the **wrong reason**; after the widening the field is
optional because **the engine can answer *no controller***. Touch **nothing else** in this file:
`:2248`'s wire mirror is **3-ii's** (R1).
**Do NOT touch `client/src/components/stack/StackEntry.tsx`** — its `:210` reader
(`details?.controller ?? entry.controller`) is the unforced reader L7 identifies, and it is
chartered to **3-ii** (§8).

**Step 7 — the forced test repairs (test files; excluded from T2; real edits).**

1. `crates/engine/tests/integration/cr733_resolved_stack_push.rs` — the `matches!` inside the
   assertion whose message is *"the applier must refuse a controller that is not a player in this
   game"*: `Err(…::UnknownController(p)) if p == PlayerId(99)` → `p == Some(PlayerId(99))`. A
   **compile error** repair, not a judgement. **Leave `:146-151`'s already-closed guard alone** —
   `landed_controller.is_some()` + `assert_eq!(push.entry.by_default_controller(),
   landed_controller)` is the run's one already-closed fail-open site and
   `phase-3-planner-inputs:301-307` says do not re-close it.
2. `crates/engine/tests/integration/spell_controller_is_derived.rs` — the assertion whose message is
   *"StackEntryDisplay.controller must be the LIVE controller"*: `display.controller, thief` →
   `display.controller, Some(thief)`. **Also**: §(g)(1) records a stale transcription in this file (a
   quoted `FilterContext::from_source_with_controller(entry.id, entry.controller)` call whose field
   read phase 1 routed). **Out of 3-i's span and explicitly NOT adopted** — nothing 3-i does
   falsifies it further, and E7's repair is a restatement, not a substitution. Recorded so it is a
   decision.
3. `crates/engine/tests/integration/combat_damage_stack_object.rs` — whatever the compiler forces
   (3 occurrences of a 3-i subject, measured). Recorded: that file contains **zero** assertions on a
   combat-damage entry's controller, so nothing is weakened.

**Step 8 — the census: its in-scope edits, last, then run it once.**

1. Delete the `".controller_for_unwidened_representation("` member from `READER_NEEDLES` (V-DEST (b)).
2. Delete the `controller_for_unwidened_representation` entry from `EXEMPT_DEFINING_MODULE`
   (V-DEST (b)).
3. The module roster: **drop one name**, and **restate the companion count as the identity the
   census's own comment says it wanted** rather than refreshing `24`/`self ×4` to `23`/`self ×3` —
   the comment at `:87-89` predicted this exact drift. **Reformulate, do not refresh.**
4. **Relocate the §(c) carried item** (§4.5): restate `:441-446`'s line coordinate **and** its
   transcribed fragment **as a concept** per **E7 (user-authorized)** — name the site by enclosing
   symbol (`stack_entry_detail`'s `controller` field-init in `engine/src/game/derived_views.rs`) and
   by the property that makes it an example (a **dotless** reader needle sharing a line with a
   field-init, constructing a `StackEntryDisplay` rather than a `StackEntry`). **The example's
   substance survives the collapse**, which is why this is a reformulation.
5. **LEAVE the plant** whose assertion message is *"the bridge's own name is not a field-token
   access"* — V-DEST (c) is a **positive** criterion and reds on its deletion, **and the plant now
   guards this plan's own three `ABSENT_CONTROLLER_*` identifiers** (§6.10).
6. **Add nothing to `PUSH_AUTHORITY_NEEDLES` or `CONTROLLERLESS_PUSH_AUTHORITIES`** — 3-i creates no
   constructor; those are 3-ii's and 3c's, and F5 is chartered to 3-ii/3-iii (§5.2).
7. Run the census **once**, with `--no-fail-fast`.
   > **ARM-LEVEL REACH GUARD — NEW IN THIS REVISION (round 2's low note 11). Expect the run to
   > execute 14 arms and report 14 passing.** The number is re-derived, not carried:
   > `grep -c '#\[test\]' crates/engine/tests/integration/stack_entry_controller_classification_census.rs`
   > → **14** at this base (§1.2). **A report of fewer than 14 executed arms is a FILTER DEFECT, not
   > a green** — this run has already lost a round to `ok. 0 passed; 2780 filtered out` with exit 0,
   > and step 9 leg 1's suite-level guard ("expect 2 pre-existing card-data failures") does **not**
   > catch it.
   Then read **four** arms specifically:
   `no_reader_line_totals_the_option_into_a_seat` (**both** failure classes — §5.2, and the scenario
   destination is the one to read hardest), `every_population_member_carries_a_classification`
   (**both** the per-root reader-key floors (§5.1) **and** the untagged-member arm (N7) — different
   warrants in one function), `every_term_3_tag_names_its_surface_and_why_it_must_show`, and
   `every_line_keyed_coordinate_still_matches_its_reason` (measured insensitive — if it reds,
   something outside this plan's model moved).

**Step 9 — verification, risk-scaled, with the lock discipline.**
`cargo fmt --all` directly. Then, **each leg under its own `flock`, with an isolated target dir**:

```sh
CARGO_TARGET_DIR=/home/rajah/.cache/cargo-target-onstack-3a CARGO_INCREMENTAL=0 \
  flock /tmp/claude-1000/cargo.lock nice -n 19 cargo <...>
```

**Tilt is NOT running here** (detect: `tilt get uiresource clippy >/dev/null 2>&1`; exit 0 = up), so
Tilt-first does not apply and the fall-back is direct cargo under the lock, which the
**orchestrator** owns (claiming it is a commit).

**FIVE legs. Leg 5 is NEW in revision 2 and closes round 2's material gap 5.**

1. `cargo test -p phase-engine --no-fail-fast` — the census, V-C1-DISP/V-C1-FENCE, V-FENCE-ADMIT,
   V-SERDE-SHAPE, V-RC, V-ABSENT-SPELL's scenario half. **`--no-fail-fast` is required**; **expect 2
   pre-existing card-data failures** (the second,
   `giada_metallic_mimic::entry_projection_coverage_over_the_export`, lives in `shard_3`) and **do
   not regenerate `client/public/card-data.json`.** *(Suite-level reach guard. The arm-level guard for
   the census is step 8.7's 14.)*
2. **`cargo test -p phase-llm`** — **load-bearing:** V-ABSENT-SPELL's and V-T3-LLM's assertions live
   in `render/game.rs`'s and `game_decision.rs`'s **inline** modules, which `-p phase-engine` does
   **not** build. Omitting this leg would leave two of the four spelling pins unrun and the gate
   would report a green that never executed them. **Self-sufficient at this base, re-verified in this
   revision:** `crates/phase-llm/Cargo.toml`'s `[dev-dependencies]` carries
   `engine = { path = "../engine", package = "phase-engine", features = ["test-support"] }`.
   *(Revision 1 had verified this only for `manabrew-compat`; round 2 measured it for `phase-llm`
   too, and I re-read the manifest.)*
3. **`cargo test -p manabrew-compat`** — same reason, for V-C5 and `ABSENT_CONTROLLER_ID`. That
   crate's manifest already declares the `test-support` dev-dependency its tests need, with its own
   comment that otherwise *"the crate's tests fail to compile with E0603 under `cargo test -p
   manabrew-compat`"* — so the leg is self-sufficient at this base.
4. `pnpm --dir client run type-check` — needs **no** cargo lock and no Rust build. It **confirms
   rather than discovers**: §4.2's mirror branch is settled by reading.
5. > **NEW — THE CLIPPY LEG (round 2's material gap 5).**
   > ```sh
   > CARGO_TARGET_DIR=/home/rajah/.cache/cargo-target-onstack-3a CARGO_INCREMENTAL=0 \
   >   flock /tmp/claude-1000/cargo.lock nice -n 19 \
   >   cargo clippy -p phase-engine -p phase-llm -p manabrew-compat --all-targets -- -D warnings
   > ```
   > **Why it is required.** CI enforces `clippy -D warnings`; **Tilt is not running**, so this
   > plan's own fallback rule governs, and legs 1–4 carry no clippy at all. 3-i adds one `fn`, three
   > `const`s and four `let` bindings, **deletes a `fn` with its rustdoc**, collapses a `match`, and
   > rewrites reader lines across **9 production files in 3 crates** plus 4 test files.
   > **`--all-targets` is required** so the inline `#[cfg(test)]` modules (where U4's spelling pins
   > and U3's fence test live) are linted, not only the lib targets.
   > **The three package flags mirror legs 1–3 for the same reason:** `-p phase-engine` cannot build
   > the other two crates' inline test modules. All three package names re-verified
   > (`crates/engine/Cargo.toml:2` → `phase-engine`; the other two manifests' `name` keys).
   > **`--workspace` is FORBIDDEN here** — `crates/feed-scraper` → default-featured `reqwest` →
   > `native-tls` → `openssl-sys` fails for want of `libssl-dev`, exiting **101 with zero rustc
   > diagnostics**, which is a **cannot-answer, never a red**. If a workspace-wide clippy is ever
   > wanted, `--exclude feed-scraper` is mandatory.
   > **What this leg would catch — stated as CANDIDATES, explicitly NOT as measured predictions.**
   > Whether any given class fires is build-settled and I have run zero compiling cargo commands;
   > **the gap is in the verification plan regardless of which class fires**, which is why the leg is
   > added rather than a prediction. The classes a rewrite of this shape plausibly introduces:
   > **unused imports** after the bridge's deletion and after the two inline-test callers are
   > re-expressed (step 3.6/3.9); **`clippy::uninlined_format_args`** on the four rewritten `format!`
   > sites (step 5); **needless borrows / redundant clones** at the four new `let` sites and at the
   > MG2 fixture's `persisted.clone()`; **`clippy::redundant_closure`** around the new helper;
   > and — the one that is **already measured in-repo** — the identity `map_or_else` form at the
   > collapsed arm, which `derived_views.rs:2817-2822` records as **REJECTED**
   > (`clippy::unnecessary_option_map_or_else`), *"and the explicit match is the only form that is
   > both admissible and green."* **That in-repo measurement covers the arms' SHAPE only** (§4.5) and
   > is not a substitute for running the lint.
   > **One dead-code interaction worth naming, because L10 and MG5 meet here:** `ABSENT_CONTROLLER_ID`
   > is **file-private**, so if its consumer is ever removed this leg is what reds on the unused
   > const. The two `pub` engine constants get no such diagnostic — which is exactly the reach limit
   > V-ABSENT-SPELL now states (§6.10).
   > **A TypeScript analogue is explicitly DECLINED with its reason, rather than omitted:** 3-i's
   > only client edit is a **rustdoc-comment rewrite** on a declaration whose type does not change,
   > so leg 4's `type-check` is sufficient and `pnpm lint` adds nothing a comment edit could red.
   > Recorded so the asymmetry is a decision.

**`--exclude feed-scraper` is required** on any workspace-wide check. **Never `cargo clean`, never
`cargo-sweep`** — deleting artifacts mid-build corrupts fingerprints and forces a full dependency
rebuild. State the `cargo test`-for-`cargo-nextest` substitution in the commit message; never make it
silently.

---

## §8. DEFERRAL LIST — within the charter's allowlist (§5.4, lines 1154-1168), nothing added

Audited item by item against the charter's **twelve** bullets by round 1 and **re-run item by item by
round 2** — *"charter §5.4 (lines 1154-1168) carries 12 bullets; §8 carries all 12, correctly
phase-attributed, plus one charter-attributed restatement (§(h)/CR 608.2h) — nothing added"* —
and carried unchanged, with one row sharpened by L7 and one by L8. **Labelled BORROWED from round 2
for the per-bullet attribution** (§5.4); I re-read charter §5.4 itself.

- `StackEntry.controller`'s own widening, `StackEntry::combat_damage`, claims 1 (the `StackEntry`
  half), 2, 6, 7 → **phase 3-ii**
- the **wire** mirror (`types.ts:2248`) and its two consumers
  (`client/src/components/animation/cardVfx/cardFlightSpecs.ts:101`;
  `client/src/components/stack/StackEntry.tsx:212`/`:215-218`), and **V-R2F** → **phase 3-ii**.
  **SHARPENED BY L7:** that file's `:210` — `const liveController = details?.controller ??
  entry.controller;`, with `details?: StackEntryDisplay` at `:64` — is a **production reader of
  `StackEntryDisplay.controller` outside 3-i's nine paths**. It is **UNFORCED at 3-i** (the mirror
  type is unchanged and `None` is unreachable, so bytes and behaviour are identical) and it is
  **3-ii's by R2**. Named here so 3-ii's planner does not have to rediscover it, and so §6.2's
  lockstep claim can be read as what it is: *"no **FORCED** reader outside the nine paths."*
  *(Both client paths are written from `client/` down: `damageCause.ts` is
  `client/src/animation/damageCause.ts`, **not** under `cardVfx/` — minor 4.)*
- the four rendered-absence spellings' **behavioural** assertions, **and the assertion that any
  render still CONSUMES each constant** (L10) → **phase 3-ii**, which **imports U4's constants rather
  than re-transcribing the spellings** (§4.3.1)
- the instrument reader's retirement, **§(a)/MED-3's four-branch disposition**, the fate of the two
  rustdoc cross-references 3-i corrects or relocates, and the four prose claims whose referent the
  retirement removes (V-PROSE-ii) → **phase 3-ii**
- **§(h)/CR 608.2h at `last_known_permanent_controller`** → **phase 3-ii**. Measured: 3-i gets **no
  type error** there and changes nothing there
- **D-FENCE-ADMIT's behavioural consequence** — the first board on which a captured fence can hold
  `None`, i.e. the first board on which the `null` encoding is **produced** by `capture` rather than
  only admitted by the decoder → **phase 3-ii** (V-RT3); **its enforcing restore-admission gate** →
  **phase 4**. **SHARPENED BY L8: 3-ii must discharge V-RT3 leg (b) by SUBSTITUTING A REFUSAL
  ASSERTION FOR THE COMPARISON its prose names** — under (γ) the forgery never decodes, so the named
  comparison cannot execute and would pass **vacuously** if written as a comparison (§6.10's handoff
  paragraph)
- every behavioural leg requiring a controllerless entry (V-R2, V-R1, V-R1F, the seven vocabulary
  legs, V-WA) → **phase 3-ii / 3-iii**
- the census's push-authority roster and the `EXEMPT_DEFINING_MODULE` occurrence-count arm →
  **phase 3-ii**. **F5 is chartered here too** (charter rev 5 `:1601`: *"CARRIED SETTLED WITH
  MODIFICATION into 3-ii (mechanism) and 3-iii (further rows)"*), which is the measurement behind
  §5.2's MG4 repair
- `PROTOCOL_VERSION` and every protocol surface, **including both hand-maintained registries**
  (`protocol/baseline.json` and the directory `protocol/changes/` — **directory form, not a glob**;
  and `client/src/network/protocol.ts`'s version-history block) → **phase 4**
- the replay and restore admission gates; the write authority's kind exhaustiveness; parent-charter
  row 3 → **phase 4**
- the first production push, the 5-P roster's re-adjudication, a new manabrew unsupported-capability
  code → **3c**
- `cargo ai-gate` → **3d**
- `StackObjectClass` and the remaining 3b/3c/3d list → **not in this run**

**Carried items declined with their reasons rather than omitted (the four extras round 1 audited and
round 2 re-confirmed):**

- **`expression_end`'s literal-blindness** → **not in this run** (§7.4 defers it). **Its one live
  consequence, stated as a constraint rather than as a hazard:** it is the declared **fail-OPEN**
  under-reach bearing on a COMPLETE verdict — and §4.3.3's restated constraint 3 bounds it to
  *unbalanced delimiters inside literals*, which the absence vocabulary is forbidden to carry.
  **Round 2 confirmed the residue runs in both directions** (unbalanced closer fail-opens; unbalanced
  opener fail-closes) and that the constraint forbids both.
- the five pre-existing out-of-span `CR 603.7a-c` / `a-b` citations → **not in this run** (E1 records
  them as a standalone cleanup, explicitly not charter work)
- §(g)(1)'s stale transcription in `spell_controller_is_derived.rs`; the Rust rustdoc's *"as
  `stack::stack_object_controller` derives it"* looseness → **not in this run**, each declined with
  its reason in §7 rather than omitted
- §(h)/CR 608.2h is listed above as 3-ii's, which is a restatement of the charter's own 3-ii
  attribution (§(h)/CR 608.2h, charter `:588`/`:1286`/`:1313`), not an addition

---

## §9. OPEN DECISIONS THIS PLAN MADE THAT THE CHARTER ATTRIBUTED TO IT

| decision | charter's position | **this plan's** |
|---|---|---|
| **D-FENCE-ADMIT** | attributed; **deliberately NOT pre-empted** (CMD-FENCE-OPT 0 of 7 → no existing art to copy); charter's §15 names it the document's **weakest link**; the author's own view is (γ), labelled a view | **DECIDED: the charter's (γ) AS DEFINED at `:989`** — *"missing is still refused; `null` decodes to `None`."* Lead ground: **only this branch leaves the frozen 3-ii row V-RT3 true**, with the α/β/γ truth table measured (§4.1) and audited row by row by round 2. Mechanism: **a field-level `#[serde(deserialize_with = …)]` with no `default`** — existing art in the same file on the same production restore path (§3.4), so the charter's *"no existing art to copy"* premise is **falsified by measurement**: there is art, it was just on a different field. **And its composition with the container attribute is ALSO in-repo art** (§3.5, new in revision 2), which is why this decision now carries **no unmeasured conjunct**. The case against is written out in full; the single named fallback is route (ii) **with its cost stated** |
| **D-SERDE-SHAPE** | recommended, labelled a recommendation, ruled charter-altitude | **ADOPTED**, plus two measurements the charter lacks (the live in-repo decode leg at `derived_views.rs:6302-6304`; the second in-repo precedent for retaining `default`), **with N6's populations named at every point of use** — **and, new in revision 2, reported as its own unit (U2)** rather than filed under a type-scoped warrant it does not fall under |
| the four rendered-absence spellings | attributed with binding constraints | **DECIDED** (§4.3), under **one uniform structural rule** and **one NAMED VOCABULARY (D-ABSENT-VOCAB)** so the spellings are production-pinnable and the one-absence-word decision is structural. The one deliberate non-uniformity (`"none"` at the fingerprint) is argued **and asserted as a register property**. **New in revision 2: reported as its own unit (U4)**, because its four spellings are deliberately non-uniform and none is any destination's type |
| `UnknownController`'s rendered form | the site's own tag decides it | **ADOPTED** the derived `{0:?}`, **and stated that it did** (§4.4) |
| **M9's §(c) carried item** | *"must say whether the deletion closes it or relocates it, and must not consume it in silence"*; charter's reading, **offered not imposed** (`:1596`): **closes** | **RELOCATED, not closed** — the charter's reading is **wrong on a measured ground**: the prose key is at **census `:441-446`**, not in `derived_views.rs`, so the deletion is the event that *falsifies* it. `git grep -n "derived_views.rs:"` → exactly one hit. Repaired by **E7's mandated restatement-as-concept**, never substitution. Round 1 judged this reading **better than the charter's** |
| the two rustdoc cross-references | *"3-i must say which it corrects and which it records as superseded"* | **DECIDED**: `:22026` **corrected**; `:22043` **relocated in place by inlining the measurement** — because both sit in a rustdoc **3-ii deletes entire**, so relocating *into* it is a no-op (§6.10) |
| where the absence-vs-`null` distinction LIVES | not addressed | **the FIELD attribute, not the delegating `impl Deserialize`** — round 1's architectural point adopted in substance and corrected in detail (§6.4) |
| **(new in revision 2; WARRANT CORRECTED in revision 3) WHERE THE UNIT BOUNDARY FALLS** | **3-i's chartered band is `1 or 2`** — charter **`:1252`, inside §5, 3-i's own section**: *"T1 = 1 under the charter's unit definition, 2 under the strictest alternative reading."* **And the same §5 paragraph rules at `:1259-1261`: *"D-FENCE-ADMIT adds no unit: it is the same mechanic's third destination declaring absence, and it is the decision the other two already carry."*** *(The "up to 7" band revision 2 cited here is **`:1489`, inside §7 — phase 3-iii's**, not 3-i's; see §0.2 and §0.6/M1.)* | **T1 = 4, which EXCEEDS 3-i's chartered band — a DEPARTURE, disclosed as one, and U3 is precisely the unit `:1259-1261` says does not exist.** **The warrant is clause-falsification, not permission (MECHANISM CORRECTED IN REVISION 4 — M3, §0.7):** `:1252`'s band is **inherited byte-identically from charter revision 4 `:907`** and was authored when `FENCE-ADMIT` occurred **0** times anywhere in the charter lineage, so it was not computed on `:1259-1261`; `:1259-1261` is what **revision 5 appended** to that carried paragraph, as its ground for carrying the band forward unchanged over a newly added, independently branchable decision row, and **rounds 1 and 2 falsified that clause by measurement** (§4.1 ground 4's opposite-direction forcing at the two serde surfaces; a decode admission is not a type) — **so the band is not re-derivable over revision 5's own decision set, and `:1252` does not foreclose T1 > 2.** U1's type-scoped warrant is kept **exactly as narrow as round 2 found it sound**; the three non-type decisions (U2 / U3 / U4) become units on all five criteria as §6.2 reads them; **V-C1 is split** so no row is attributed to two units. **Mine, and a DEPARTURE from charter `:1259-1261` and from `:1252`'s band — NOT a consequence of either.** **It moves no verdict: T2 = 9 < 13 fails the conjunction at every T1** |
| **(new in revision 2) the SCENARIO fallback's AUTHORITY** | charter `:1175` names *"this destination's `""`"*, scoped by position to the **manabrew** destination; F5 is settled into **3-ii/3-iii** (`:1601`) | **An EXTENSION of charter `:1175` with its own three-part argument, NOT "chartered verbatim"** (§5.2). The question the plan previously skipped is asked and answered: **F5 licenses an additive declaration IN THE CENSUS, not a declaration at `scenario.rs`**, and F5's own roster family is about push authorities and is 3-ii/3-iii's. **Mine, labelled** |

---

## §10. MEASURED / BORROWED / UNMEASURED — my own claims, in §14.2's form

### MEASURED BY ME, in `/home/rajah/git/phase/.claude/worktrees/onstack-3a` at `ce362596`, read-only — **zero compiling cargo commands, no cargo lock, nothing committed, staged, pushed or stashed, porcelain 0 on entry and on exit, PRs #8896/#8899/#8911/#8901 untouched, no subagents spawned**

**Identity:** charter (2550 lines / md5 `46397b7bfe1fc5a2c9e1b49449aebe89` / the paired `-review-4`
file); round 13 (3111 / `c675ebc4864513e4d1f2665c06765981`); revision 1 (**2122** /
`cb03c0372cbeed20c292db3817ff36f8`); round 2's review (**156** / sha256 `3ac072b125ee30ef784dc127…`);
round 1's review (**99** / sha256 `3c93f4a29e4a524574a3ad09…`); revision 0 (1548 /
`ee9aa1f1a0921297d140637f37a098df`); `HEAD` `ce36259618e94c4dd6854ae3c524b073585140cd`, tree
`d3345d6d70c0b8bd40ab3fc0d6d2e721cb0ca013`, porcelain 0; the rules copy's md5
`89cb0227aa6a4e0b2510e3b4c4e45cb2`. **`phase-charter-FROZEN` not opened.** Every count by `wc -l` /
`grep -c`, never carried.

**The authorization set, from its own command:** `grep -n 'Authorized by the user'` over the errata →
exactly **E6 (`:275`), E7 (`:347`), E8 (`:430`)**; and **E1's own header read** (`:16-17`) — **E1 is
not a user authorization.**

**THE FIVE MEASUREMENTS THAT CARRY ROUND 2's REPAIRS — items 1–5, carried from revision 2 and
re-measured by round 3, all holding — PLUS THE TWO THIS REVISION ADDS, items 6–7, which are M1's and
M2's repair evidence:**

1. **MG3 / A6 — `crates/engine/src/types/format.rs`, read in place with my own coordinates:** derive
   `:592`, `#[serde(remote = "Self")]` `:593`, `pub struct FormatConfig` `:594`,
   `#[serde(default, deserialize_with = "deserialize_range_of_influence")] pub range_of_influence:
   Option<Box<RangeOfInfluenceConfig>>` at **`:609`**, helper `fn deserialize_range_of_influence`
   `:555`, architecture rustdoc from `:676` (read verbatim, including *"the standard serde idiom for
   'derive, then validate before accepting'"*), and the delegating `impl Serialize` below it.
   **A6 is MEASURED**, with the caveat that `:609`'s co-located `default` means this instance proves
   **composition and honouring**, not the missing-field branch, which is pinned separately on
   `chosen_tappers`.
2. **MG2 — the `controller` field population and the borrowed test's real discipline.**
   `grep -rn --include=*.rs '^\s*pub controller: PlayerId,$' crates/engine/src/types/ | wc -l` →
   **33**; the same with `-B1 | grep -c '#\[serde'` → **0**, so **all 33 are required and all yield
   the identical error text**; the per-file split is `game_state.rs` 23, `resolution.rs` 5,
   `events.rs` 2, `proposed_event.rs` 2, `ability.rs` 1. **And the borrowed test's leg 3 read in
   place** (`:46607-46611` navigating `["waiting_for"]["data"]["resume"]["ManaAbility"]` before
   `.remove(..)`, on the `answered_zero` fixture; `:46612` the `PersistedGameState` vehicle; `:46615`
   the token assertion) — **the differential, which revision 1's summary dropped.**
3. **MG2(b) — the production vehicle's fixture art and its wire path.**
   `game_state.rs:49770-49779`'s `state.stack_resolution_session = Some(StackResolutionSession {
   entries: vec![StackResolutionEntryFence::capture(&entry)], … })`, read in full with all seven
   session fields; `:23779-23781`'s `#[serde(default, skip_serializing_if = "Option::is_none")] pub
   stack_resolution_session: Option<StackResolutionSession>` with **no rename**;
   `PersistedGameState::capture` at `:16646`; the existing `to_value(PersistedGameState::capture(..))`
   art at `:47601`.
4. **MG4 — charter `:1175` read in place**, with its position measured: the fallback sentence follows
   the `encode_player_id`/`String::new()` existence proof, so *"this destination's `""`"* is
   **manabrew's**. Plus **F5's reach**: `grep -n 'F5' phase-charter-round-13` → **nothing**; charter
   rev 5 `:1601` read in full (F5 → **3-ii/3-iii**, push-authority rosters).
5. **B1 — the escape route's closure, read rather than carried.** Round 13 `:3047-3053` verbatim
   (*"the **vocabulary is that mechanic's API surface**, not a second mechanic — it is **the set of
   narrowings the accessor's return type admits**, and it cannot exist apart from the accessor"*),
   quoted again at charter rev 5 `:1491-1493` **inside §7**. **⚠ CORRECTED IN REVISION 3 (M1): the
   T1 band at `:1489` is NOT 3-i's and is not cited for 3-i anywhere in this plan any more.** The
   band that governs me is **`:1252`, inside §5** (*"T1 = 1 … 2 under the strictest alternative
   reading"*), with **`:1259-1261`, inside §5** (*"D-FENCE-ADMIT adds no unit …"*) — both read in
   place by me, both quoted as the charter's, and the departure from both disclosed in §6.2, §9 and
   item 6 below.

6. **NEW IN REVISION 3 — the charter section map, re-derived from scratch.**
   `grep -n '^## ' phase-charter-revision-5` → **§5 = 722-1266 (3-i), §6 = 1267-1387 (3-ii),
   §7 = 1388-1501 (3-iii), §8 = 1502-**; then charter `:1236-1266` and `:1480-1501` read in place, so
   each of the three lines above is **assigned to its section by measurement, not by adjacency**
   (§0.2). Plus `grep -c 'alternative reading'` over **revision 2** → **0, exit 1**, which is the
   measurement that 3-i's own band was stated nowhere in the document under revision.

7. **NEW IN REVISION 3 — the unit anchor's provenance, in BOTH checkouts.**
   `.claude/skills/engine-implementer/SKILL.md` **`:171`** in the worktree (50907 B) and **`:51`** in
   the main checkout (35759 B): the quoted body is **identical**, the trailing sentence differs
   (*"the gate must not trip on it"* vs *"predictive triggers must not trip on it"*). And
   `grep -n 'checklist pass'` over **charter rev 5** → **no hit**, so the anchor is the **run's**,
   not the charter's own text — which is why §6.2 now cites it with its checkout (§0.2's
   per-checkout rule) rather than as *"the skill's definition"* or *"the charter's"*.

**Also new, supporting the smaller repairs:** **L7** — `StackEntry.tsx:64` and `:210` with the
comment at `:205-209`, read in place. **L9** — the fence's container and field attribute set
(`:21348` derive, `:21349` `remote`, 7 fields, attributes only on `:21359` and `:21364`). **L11** —
`grep -c '#\[test\]'` on the census → **14**. **MG5** — all three package names
(`crates/engine/Cargo.toml:2`, and the `name` keys of the other two manifests) and **both** consuming
crates' `[dev-dependencies]` carrying `features = ["test-support"]`, including `manabrew-compat`'s own
E0603 comment. **MG6** — CR 400.7 verbatim (and its own *"This rule has the following exceptions."*
tail), CR 113.7a verbatim, and the fence's rustdoc at `:21340-21343` using 400.7 for entry-locality.
**§4.5** — `derived_views.rs:2795-2830` read in place, including the clippy MEASURED note at
`:2817-2822` and the `None =>` arm at `:2823`.

**Charter figures re-run:** **CMD-16 = 16** with its full per-file breakdown. **CMD-FENCE-OPT = 0 of
7**, with its paired positive. **CMD-OPT, all three populations: 6 `Option`-BEARING / 5 plain
`Option<T>` / bare-`default` 1, on `controller`.** The term-3 tag population (10 tags / 7 files) and
**all ten tags read individually**, yielding **four** falsified arrow-target type spellings against
the charter's two, with the two non-falsified as the control. **Note 1 at 11.** **Note 3**
(`:21501` `source_id`; tag `:21502-21504`; `PlayerId` on `:21503`). **Note 4** (`:1400` `#[error]`,
`:1401` the variant, `:1402-1403` a different variant; derives at `:1394` carry no serde). The
fence/error/`UnknownController` **mirror-free sweep → exit 1**. The fence's only widened-member read
→ **exactly one line** (`:47676`).

**The fence, read in full:** the rustdoc `:21340-21343`; derive `:21348`; `#[serde(remote = "Self")]`
`:21349`; all **7** fields with their attributes; `StackResolutionEntryProvenance`'s five variants
and `TriggeredAbilityProvenance`'s nine fields (**none carries a `controller` field**, which is why
leg (4b)'s bare vehicle is useful but **not** by itself token-discriminating — deeper nested types
such as `ResolvedAbility` and `GameEvent` do carry `controller` fields, per the 33-member
population); the custom `Deserialize` `:21417-21425`; `Serialize` `:21411-21415`; `capture`;
`matches_captured_entry` = `self == &Self::capture(entry)` (`:21545-21547`); the existing round-trip
(`:47770-47772`) and the ambiguous/forged refusal legs (`let`s at `:47778`/`:47785`, assertions at
`:47781`/`:47788`) with the `remove("target_pins")` fixture technique (`:47745`) and the **navigated**
provenance removal at `:47747-47752`.

**The (γ) mechanism, read in full:** `deserialize_required_chosen_tappers`'s rustdoc
(`:10897-10915`, including its `⚠ MEASURED` serde-derive record), its three-line body
(`:10916-10922`), the field it attributes (`:11009-11010`, **no `default`, no `skip_serializing_if`**)
with its own rustdoc, the pinning test `chosen_tappers_pre_option_wire_shape_is_rejected`
(`:46527-46618`) **in all legs including its `.as_object().get()`-not-indexing vacuity comment**, and
the sibling rustdoc restating the same fact from the other side.

**V-RT3's text, verbatim at charter `:1305`** — both legs — which is §4.1's lead ground. And charter
`:989`'s (γ) definition, `:991-993`'s obligation, §5.4's deferral allowlist (lines 1154-1168), and
`:1168-1180`'s seam notes read in place (which is where `:1175` sits).

**The census and `source_census`, read where they govern me:** `READER_NEEDLES` (5 members);
`FORBIDDEN` `:2477`; `has_identity_map_arm`; `forbidden_totaling`; **`expression_end` `:2916-2930`
(literal-blind — a bare depth walk with no quote handling)**; **`chained_tail_within` `:3047-3080`
(`let mut depth = 1i32;` — the derivation of restated constraint 3)**; `reader_chained_tail`;
`ChainTail`/`ChainTailLimit`; `enclosing_fn_body_end_in`; `reader_roots`; **`code`/`code_span` at
`crates/engine/src/source_census.rs:61-85`**; the no-totaling arm's body and its tag-window rule
(`:1328-1330`); **the untagged-member arm `:1875-1881`**; `term_3_head_defects`' three token checks;
`every_population_member_carries_a_classification`'s body **including its per-root floors**;
`line_keyed_entries()` and all three line-keyed constants;
`caller_composed_5k_rosters_still_match_the_tree`; `BUCKET_A_ROUTED`'s members;
`defining_module_occurrences`' **receiver-base rule**; `EXEMPT_DEFINING_MODULE`; the module roster and
its companion count; the plant and its sibling art; **the arm count (14)**.
**The per-root reader-needle occupancy table (§5.1), needle by needle and root by root.**

**The four rendered destinations, each read in place** (`scenario.rs:4574-4586`;
`render/game.rs:150-161`; `game_decision.rs:171-183`; `manabrew-compat/src/lib.rs:3588-3606`,
including `owner_id`'s warrant and its live `.unwrap_or_default()`). **One inline `#[cfg(test)]`
module in each of the four files.** **Both consuming crates depend on `phase-engine`** and **both
consuming files already import `engine::types::game_state`** (`render/game.rs:15`,
`game_decision.rs:13`).

**The display side:** `derived_views.rs:128-134`; `:2795-2830` (the collapse's whole block);
`:6302-6304`'s live no-`controller` decode leg; the forced `StackEntryDisplay` literal; the two
unforced decode legs. `encode_player_id`'s body; `seat_label`'s body and image; `types.ts:2309-2312`.

**The §(c) prose key located:** `git grep -n "derived_views.rs:"` → **exactly one hit**, census `:441`,
read in full with its transcribed fragment. `fantastic_four_bounded_loop.rs` names no 3-i subject
(exit 1, against a paired positive of 13); `owner_printing_carriers.rs` has zero `controller` tokens
(exit 1).

**All CR citations as number + quoted sentence in THIS worktree's copy, re-verified by me in this
revision** — **112.2** (`:729`), **113.8** (`:809`, including its `603.7d–f` closing sentence),
**109.1** (`:580`), **510.1** (`:2399`), **400.7** (`:1955`), **613.1b** (`:2968`), **113.7a**
(`:807`) — plus the `603.7` range census (6 occurrences, all `603.7d–f`). *(Line numbers recorded
only to show the grep fired; they are NOT carried as citations — the file is gitignored and differs
per worktree, so every annotation is number + sentence.)*

### BORROWED AND LABELLED AT THIS POINT OF USE (§(zz.4))

Enumerated in **§5.4** and labelled again at each use. **Round 2 produced several measurements I
borrow; the table in §5.4 says which I re-ran and which I did not.** Summarising the split:

| borrowed from | item | re-run by me? |
|---|---|---|
| the run's earlier executor | the 3-i seam's green tree `28779 / 6 / 19`, `6 = 2 known card-data + 4 census`; `tsc` exit 0; the byte-exact revert | **No — not re-probed, by instruction.** Verified half vs executor testimony distinguished at every use |
| serde's own release history | `#[serde(transparent)]` as a serde-**version** fact; `missing_field`'s byte-identity across 1.0.228/1.0.229 | **No.** **No decision depends on either** — and after MG2's repair V-FENCE-ADMIT does not rest on the error text at all |
| the run | the census's **14** arms *passing* at this HEAD; round 4's 21-member prose-layer bound; the `cargo-nextest` substitution | **The 14 I re-derived as a count** (§1.2) and made step 8.7's guard; *which* arms pass remains borrowed. The 21-member sweep I did **not** re-run |
| **round 1** | *"no production reader … outside the nine paths"* | **SUPERSEDED by round 2.** True in substance, **false as worded**; every use now reads **"no FORCED reader"** (L7) |
| **round 1, re-run by round 2** | §8 vs charter §5.4 — 12 bullets, nothing added | **No.** Round 2 re-ran it item by item; I re-read §5.4 itself |
| **round 2** | the fence's three **fail-closed** consumer sites | **No.** Used only to *weaken* an objection I already answer (§4.1) |
| **round 2** | the both-directions residue of restated constraint 3 | **No** for both-directions; **yes** for the depth-1 derivation |
| **round 2** | *"`"by P{}"` is the only literal in any window"* across all four destinations | **No** for the four-destination sweep; **yes** for the balance audit of `"by P{}"` |
| **round 2** | **no tenth production path** (the T2 = 9 re-derivation over its own sweep: `lobby-broker/src/protocol.rs:903`, `client/src/network/protocol.ts:520` prose-only; `visibility.rs`, `server-core/src/session.rs`, `period_confirm.rs` construct via `capture` only; `StackDisplay.tsx`/`StackTargetArcs.tsx` zero tokens; `engine-wasm/src/lib.rs:4165` a comment) | **No.** I re-derived T2 = 9 over **my own** scope list independently (§6.2), and round 2's sweep is the external control on it |
| **round 2** | all seven of CR 109.4's lettered sub-rules each **assigning** a controller | **No.** Read by revision 1 and again by round 2; 109.4 is cited nowhere in my prescriptions |
| **round 2** | `StackEntry.tsx:210`; `format.rs`'s art; charter `:1175`'s scope; CR 400.7's text; `phase-llm`'s test-support dev-dep | **YES — each re-read in place** (coordinates in the MEASURED section above) |

**One borrowing reduced rather than carried:** the charter asserts *"no test pins the fence's
required-`controller` refusal"* without a paired positive, which §2.2's own rule forbids. The paired
positive is supplied (`remove("target_pins")` → 4 hits in 2 files) and the claim survives.

#### ROUND 3's MEASUREMENTS — which I re-ran in revision 3, and which I borrow (NEW IN REVISION 3)

Round 3 re-ran revision 2's load-bearing borrowings itself and **all of them held**; it also added a
**positive control of its own** to MG2's instrument. **This revision's two findings are both
read-only and neither turns on a build, so I re-ran exactly the measurements the repairs rest on and
borrow the rest — labelled, not silently inherited.**

| round 3 measurement | re-run by me in revision 3? |
|---|---|
| the **charter section map** (`grep -n '^## '`) and the three charter lines `:1252`, `:1259-1261`, `:1489`/`:1491-1493` read in place | **YES — re-derived from scratch**, which is M1's whole basis (§10 item 6). I did not take round 3's coordinates on trust |
| `grep -c 'alternative reading'` over revision 2 → **0, exit 1** | **YES** |
| revision 2's **own text** — §6.2's criteria table, the unit list, §7 step 2's four interleaved legs, §2's skill table, the L12 caveat ledger | **YES — read in place**, which is M2's whole basis (M2 needs no external fact) |
| the **anchor's** text and provenance | **YES, and extended**: both checkouts' coordinates and the differing trailing sentence, plus `grep -n 'checklist pass'` over the charter → **no hit**. Round 3 called the anchor *"the charter's"*; it is the run's |
| the `U2`/`U3`/`U4` reference census — **31 / 31 / 39** lines over **`phase-3i-plan-revision-2`** (`grep -c '\bU2\b'`, `'\bU3\b'`, `'\bU4\b'`), the population the churn estimate was formed against | **NOT ROUND 3's — BORROWED FROM REVISION 2** (M2 REPAIRED IN REVISION 4, §0.7). Round 3's 104-line review contains **no census**: `grep -n '31\|39\|reference census'` over it returns only `:7` (identity hashes) and `:17` (the `:1489` citation). **Re-run by me over revision 3: 41 / 40 / 49.** Nothing now rests on either figure — §6.2's churn clause names its command instead of an integer (L1) |
| **MG2's 33/0** and round 3's **own added positive control** (`-B1 \| grep '#\[serde'` firing on `target_pins` at `ability.rs:3094`, `resolution.rs:264`, `game_state.rs:21359`) | **No — borrowed.** Revision 2 measured 33/0 and round 3 re-measured it **and** supplied the instrument's positive control. **I add nothing and lean on nothing new** |
| the recovered MG2 **differential**, the production vehicle's art and the wire path `["stack_resolution_session"]["entries"][0]` | **No — borrowed** (revision 2 measured, round 3 re-verified) |
| `format.rs`'s A6 art; MG5's three package names and both dev-deps; MG6's **seven** CR citations and the whole annotation surface; L7's `StackEntry.tsx:210`; L9's attribute set; L11's **14** arms; §8's **12** bullets; the **15**-row tally row by row; the **no-tenth-path** sweep (incl. round 3's own independent narrow sweep adjudicating `engine.rs`, `visibility.rs`, `server-core/src/session.rs`); the **mirror-free** sweep; the probe spec's "unchanged in substance" diff | **No — borrowed, and this is the load-bearing borrowing of revision 2.** Round 3 re-ran every one of them and reported them all holding; **none of them is touched by M1 or M2**, so re-running them would buy nothing a round-4 reviewer could not already read in round 3's own verdict |
| census coordinates behind L12's ledger — `chained_tail_within` `:3047`/`:3061`, `expression_end` `:2916`, the depth-0 comment `:3056-3060`, and `owner_id`'s live `.unwrap_or_default()` at `manabrew-compat/src/lib.rs:3603-3605` | **No — borrowed** from revision 2 and round 3. **Stated explicitly because the §0.6 note's fold-in PLACES constraint 2 against that last coordinate without re-reading the file**: the placement is mine, the coordinate is borrowed, and the ledger says so at the point of use |
| the seam's `28779 / 6 / 19` green-tree probe | **No — not re-probed, by instruction** (unchanged from revision 2) |

**Zero compiling cargo commands were run in this revision**, no cargo lock was taken, nothing was
committed, staged, pushed or stashed, no PR or worktree listed in the constraints was touched, no
subagent was spawned, and the worktree's porcelain is **0** on entry and on exit at `ce362596` /
tree `d3345d6d`.

### UNMEASURED — named, labelled, and each with its contingency written out

| assertion | status | **what changes if it comes back the other way** |
|---|---|---|
| **A1** — `no_reader_line_totals_the_option_into_a_seat` passes against §4.3's **two-destination** candidate, on **both** failure classes | **UNMEASURED.** Derived in full in §5.2 from `expression_end`, `chained_tail_within`, `reader_chained_tail`, `forbidden_totaling` and `enclosing_fn_body_end_in`, all read; traced char by char. **It is a reading of a hand-traced character walk and I am not promoting it.** Probe **requested, accepted, queued**; **spec RESTATED in §5.2 and UNCHANGED in substance** — vocabulary, hoist shape and both destinations identical to revision 1's | A **token-class** red at manabrew → the boundary was missed and `owner_id`'s `.unwrap_or_default()` was dragged in; shorten the window and re-probe. A **truncation-class** red at **scenario** → **restated constraint 3 is falsified at the destination that motivated it, and per L12 constraint 1 falls with it.** The response is the fallback below, **stated as MY EXTENSION of charter `:1175`, not as chartered** (MG4): an **additive census declaration** that this destination's encoding is a non-seat encoding, with the three-part argument in §5.2 — charter `:1175`'s own sentence reads *"this destination's `""`"* and is scoped by position to **manabrew**, and **F5 licenses a declaration IN THE CENSUS, not at `scenario.rs`**, and is itself chartered to 3-ii/3-iii. **No §4 decision, no Verification Matrix row and no T2 figure moves either way** |
| **A2** — after the needle deletion, `every_population_member_carries_a_classification` clears `manabrew-compat/src`'s floor and **reds** on `phase-llm/src` under the deliberately partial candidate | **UNMEASURED.** The per-root floors, the needle occupancy and the file counts are all **measured** (§5.1); what is unmeasured is that the arm **fires** as its body reads. The `phase-llm/src` red is the **designed positive control**. **This plan does not promote A2 and does not lean on anyone's reading-level verification of its mechanism** (round 2 re-confirmed that discipline by grepping every "orchestrator" mention in revision 1) | If `phase-llm/src` stays **green** at 0 members, **§5.1's finding is wrong and §4.3.3's constraint 4 is RETRACTED.** The uniform `let` rule survives on **1, 2, 3-restated and 5** (with L12's independence caveat), so the four spellings do not change; the plan stops asserting a spelling-**placement** constraint for `manabrew` and `phase-llm`, and **V-CENSUS-i drops its per-root reach-guard row — but NOT its tag-window row**, whose warrant is the untagged-member arm and is independent (N7). **No §4 decision and no T2 figure moves either way** |
| **A3** — neither U3's attribute/helper nor U4's three constants adds a defining-module-key member | **MEASURED, not unmeasured**, and recorded here because it looks like an unmeasured claim. `defining_module_occurrences`' receiver-base rule read in full; **U3's helper body performs no field read at all**; the constants carry no `.controller` token; and `game_state.rs:47676`'s `fence.controller` sits in a **non-exempt** inline test fn while the census is **green at this base**, which is only possible if `fence` is unadmitted. The **executable constraints** that keep it true are §7 step 3.2 (c) and (d) |
| **A4** — every destination's **present** arm is byte-identical after the rewrite | **UNMEASURED by execution; proved by construction.** `format!("{} (by P{})", n, s.0)` ≡ `format!("{n} ({p})")` with `p = format!("by P{}", s.0)`; `{}` on `u8` ≡ `{}` on `u8::to_string()` because `ToString` is blanket-implemented through `Display`. **V-C1-DISP / V-C1-FENCE and V-T3-LLM assert it**, so execution settles it at 3-i's gate | if byte identity fails, V-T3-LLM reds and a `LlmDecisionMemory` value moved — a **blocking** implementation finding, repaired in the spelling, not in the design |
| **A5** — 3-i's edits leave the four non-census instruments insensitive | **MEASURED** for `every_line_keyed_coordinate_still_matches_its_reason` (zero line-keyed coordinates in 3-i's paths), `caller_composed_5k_rosters_still_match_the_tree` (two symbol counts in `stack.rs`; 3-i adds/removes no call — constraint in step 4), `bucket_a_is_empty_of_undeclared_members` (members in files 3-i does not touch), and the absence of any term-3 tag cardinality arm. **What is unmeasured is that each arm behaves as its body reads** — step 8.7's single census run, **with its 14-arm reach guard**, settles all four |
| **A6** — a field-level `#[serde(deserialize_with = …)]` **composes with the container's `#[serde(remote = "Self")]`** | **MEASURED IN THIS REVISION — promoted from UNMEASURED (MG3), and the fallback ladder is DROPPED.** `crates/engine/src/types/format.rs`: `remote = "Self"` at `:593` on `FormatConfig` (`:594`), field-level `deserialize_with` at `:609`, helper `:555`, architecture rustdoc from `:676` describing this fence's own delegate-then-validate shape (§3.5). **Caveat carried:** `:609` co-locates `default`, so it proves **composition and honouring**, not the missing-field branch; that branch is pinned separately in-repo on `chosen_tappers` (`:10897-10915`, `⚠ MEASURED`). **The two together discharge A6, and neither alone does.** *(What remains build-settled is only that the composition behaves at RUNTIME as the two in-repo instances indicate — and if it does not, the failure is a **COMPILE ERROR at 3-i's own gate**, with the single named fallback being **route (ii)** and its stated cost, **not** a 7-field shadow struct.)* |
| **A7** — the **`"by P{}"` literal is the only string literal left in any scanned window**, and it is balanced | **PARTLY MEASURED, and the split is the honest one.** **Measured by me:** `expression_end`'s and `code`'s bodies (so the blindness is a fact, not an inference), and `"by P{}"`'s own balance. **Borrowed from round 2:** the exhaustiveness of the four-destination inventory. **Unmeasured:** that the resulting window is exactly what `chained_tail_within` assembles at each site — that is A1's subject | if a literal survives somewhere this plan did not enumerate, the window at that site rests on incidental balance again; the response is the **restated constraint** (no unbalanced delimiter in any spelling), written into §7 step 5 as an executable rule for the next editor rather than left as a plan-time audit |

### What is MINE rather than the charter's, stated plainly

1. **D-FENCE-ADMIT's route (i)** — the charter's own (γ), but the *mechanism*, the *lead ground*
   (V-RT3's truth table) and the *layer* (the field attribute) are mine, and the charter's *"no
   existing art to copy"* premise is falsified by §3.4's and §3.5's measurements. The case against is
   disclosed in full and the fallback is named **with its cost**.
2. **D-ABSENT-VOCAB** — naming the three absence spellings as constants.
3. **Constraint 3's restatement** — derived from `chained_tail_within`'s `depth = 1`. It *repairs*
   rather than drops MG3-of-round-1, which is why the rule's support count is **four**; **and the
   independence caveat (L12) is stated so the four is not read as four independent supports.**
4. **M9's answer** — carried from revision 0, where the plan **disagrees with the charter's own
   offered reading on a measured ground**; round 1 judged that reading better than the charter's.
5. **The MG5-of-round-1 replacement citations** (109.1 + 510.1) and the disclosure that this copy's
   109.4 enumerates **seven** exceptions against its own "six".
6. **The unit boundary at T1 = 4** — four units, U1's warrant left deliberately narrow, V-C1 split,
   and a stated attribution rule. **Mine, and A DEPARTURE — stated as one, because this is the
   section built to disclose departures and revision 2 used it to disclaim one.**
   **It is a departure in two directions, both from charter §5, 3-i's OWN section:** from the band at
   **`:1252`** (*"T1 = 1 … 2 under the strictest alternative reading"*), which **T1 = 4 exceeds**;
   and from the clause at **`:1259-1261`** (*"D-FENCE-ADMIT adds no unit: it is the same mechanic's
   third destination declaring absence, and it is the decision the other two already carry"*), of
   which **U3 is the exact negation**. **The warrant (MECHANISM CORRECTED IN REVISION 4 — M3,
   §0.7) is that falsifying the clause removes revision 5's ground for carrying the band
   forward:** `:1252` is **inherited byte-identically from charter revision 4 `:907`**, authored
   when `FENCE-ADMIT` occurred **0** times anywhere in the charter lineage, so it was not computed
   on `:1259-1261`; `:1259-1261` is revision 5's **append** to that carried paragraph — its ground
   for carrying the band forward unchanged over a newly added, independently branchable decision
   row. **Rounds 1 and 2 falsified that clause by measurement** — round 1's B2 (blocking)
   against §4.1 ground 4's opposite-direction forcing at the two serde surfaces, round 2's B1
   (blocking) that a decode admission is **not a type**. **Revision 2 instead called this
   *"a consequence of the charter's own 1-to-7 band … rather than a departure"*, citing `:1489` —
   which is §7, PHASE 3-iii's band, not 3-i's. That claim is withdrawn in full** (§0.6/M1).
   **Nothing here asks the frozen charter to be edited**, and whether an errata entry should record
   `:1259-1261` as falsified is the **user's** question, surfaced by the orchestrator; this plan reads
   the same either way. **And it moves no verdict: T2 = 9 < 13 fails the conjunction at every T1.**
7. **(new in revision 2) MG2's differential** — that a missing-key refusal on a field named `controller` must be
   identified by a differential and a named vehicle rather than by an error token, because 33
   required fields in `crates/engine/src/types/` share that token. The *finding* is round 2's; the
   **33** and the **two-vehicle repair** are mine.
8. **(new in revision 2) The scenario fallback as an EXTENSION of charter `:1175`** — **`:1175` sits
   in §5, 3-i's own section** (§0.2), which is what makes the extension's subject-only widening
   available in the first place, with F5's reach measured and
   the three-part argument written out — replacing revision 1's *"chartered verbatim"*.
9. **(new in revision 2) MG6's split** — 400.7 for entry-locality, the derived `PartialEq` + V-RT3
   for the admission **with no CR number attached**.
10. **(NEW IN REVISION 3) The unit anchor's APPLICATION, and criterion 3's single reading.** The
    anchor is the **run's** (`/engine-implementer`'s SKILL.md, cited with its checkout), not the
    charter's text; **its operative clause has no subject at 3-i** because §2 measures that no skill
    checklist fires here; **its residual clause is an anti-inflation floor, not a merge ceiling**, and
    that reading of the clause's direction is **mine and is the load-bearing step in keeping T1 = 4**
    against round 3's preferred 3. **Criterion 3 is read once, as a recording requirement, and
    recorded as non-discriminating by construction**, with the discriminating weight named as
    criterion 2's. **The case against — round 3's T1 = 3 on §7 step 2's interleaving — is written out
    in §6.2, and the mechanical move to 3 is specified there** so a round-4 reviewer who prefers it
    can take it without re-deriving anything.

Everything else either executes a charter decision, adopts a charter recommendation with its warrant
re-measured, or reports a measurement that adds no scope path and moves no verdict.

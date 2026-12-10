# Phase 2 — planner spawn inputs

> **READ `phase-charter-errata` ALONGSIDE THE CHARTER.** The frozen charter
> carries two defects found after it was frozen, and the errata file is
> authoritative where they disagree. **E1:** all four of the charter's `CR 603.7`
> citations name `603.7d–g`, a range the Comprehensive Rules do not contain — the
> governing spelling is **`CR 603.7d-f`**, and two of the four wrong citations sit
> inside phase 3's Goal and phase 4's verification plan, so a planner reading
> only the charter reproduces the defect phase 1 repaired at 33 code sites.
> **E2:** where the charter's A2 (module-scoped field privacy) disagreed with
> phase 1's census residual, **the charter is correct** — do not reconcile toward
> the census's pre-repair wording.

**As of `CANDIDATE_SHA dd79388beb03642fdb3799ae2f554b08c523e070`** (phase 1, fix
round 4 — *pending* round-5 review, so treat this stamp as provisional), worktree
`/home/rajah/git/phase/.claude/worktrees/onstack-3a`, branch
`engine/onstack-phase-3a-ii`. Previous stamp: `035bbd7af` (fix round 3).

> **What changed for phase 2 between those two stamps.** Fix round 4 added a
> **count-free residual** to the census rustdoc declaring that construction of the
> governed field is outside every census key, in every root, in **both** spellings
> (`controller: p` and the bare field-init shorthand), and attributing **the whole
> class to phase 2** — declaring-file literals included — per the charter's
> deferral sentence at `:2217-2219`. That residual, not this file, is the
> authoritative statement; see the withdrawal notice in section (b). Phase 1 owes
> the declaration, not a construction key: adding one would be phase 2's claim
> 7(ii) performed in the wrong phase.
>
> ---
>
> **STALENESS, MEASURED (added later, at `487143518`).** This stamp is now two
> accepted-pending candidates behind — fix round 5 (`c992b1f6a`) and fix round 6
> (`487143518`) have landed since, and fix round 8 is in flight. **Nothing in this
> document's scope moved.** `git diff --name-only dd79388be..487143518` returns
> **exactly one path**, `crates/engine/tests/integration/stack_entry_controller_classification_census.rs`
> (+137/−48 across the two commits) — a test file. Every construction site,
> coordinate and engine-source claim below is therefore as current as it was at the
> round-4 stamp. This note records *why* the SHA gap is safe; it does not retire the
> re-measure instruction in the paragraph above, which stands for the same reason it
> always did: coordinates drift, and this file's own worst input was the one that
> had been "confirmed twice".
>
> ---
>
> **STALENESS, RE-MEASURED (added at `16b90d43a`, phase 1 fix round 10).** The
> claim above — "exactly one path, a test file" — **no longer holds, and is not
> refreshed to a new count on purpose.** Three engine *source* files have moved
> since the round-4 stamp as well as the census. Stated in the form that stays
> true rather than as a figure that the next round falsifies:
>
> - **The regenerating command is `git diff --numstat dd79388be..<current
>   candidate>`.** Run it; do not read a count off this note.
> - **Everything this document says about the census must be re-resolved by
>   content, never by coordinate.** The census has changed in every round since
>   the stamp and is the single most-edited file in the phase. Its `:570-610`
>   style references below are anchors to *find*, not addresses to trust.
> - **Of the moved engine source files, only `stack.rs` is referenced here, once**
>   (§(e)), and that reference is explicitly stamped "Measured in fix round 3" —
>   it is a historical observation about where rustfmt broke two comment runs at
>   that time, not a claim about the current tree. The durable rule it exists to
>   support ("any predicate keyed on a position inside a joined run must normalise
>   the joiner's marker") is independent of those wrap positions and is unaffected.
>   `layers.rs` and `ai_support/mod.rs` are not referenced at all.
>
> So the SHA gap is still safe for this document's *engine-source* claims, but for
> a different and weaker reason than before: not "nothing moved", but "what moved
> is either unreferenced or referenced only as dated history". That is a claim a
> phase-2 planner can check in one command, which is the point of writing it this
> way.
>
> Two claims died elsewhere today and are recorded here only so nobody imports them:
> the census's `(`-universal over "every key" is **false** (the three keys are
> Reader / Defining-module field / Writer, and the defining-module key matches
> `.controller` — a dot with no paren), and the "7 `SHAPE AT THIS COORDINATE:`
> fragments" figure from the round-7 declared-items file is a count without a
> population. **Neither claim appears in this document** — checked by grep — so
> nothing below depends on them.

Phase 2's chartered goal (`phase-charter-round-13:2246`): *"Privatize the field
and route every construction through the constructor."* Its scope list is at
`:2279-2280`; its out-of-bounds list at `:2286-2287`; claim 1 at `:2291-2300`.

Every coordinate below was **re-measured at this candidate**, not carried
forward. Coordinates drift; one of these inputs was wrong when re-measured, and
it is the one that had been "confirmed twice". **Re-measure again before the
phase-2 planner spawn** — a coordinate in this file is evidence that it was true
at `035bbd7af`, not that it is true now.

---

## (a) The census's registration is load-bearing and under-documented

`crates/engine/tests/integration/stack_entry_controller_classification_census.rs`
can only live as a module of `main.rs`, for **two** independent reasons, and the
doc comment should carry both:

1. **Only `main.rs` declares `source_census`** — `main.rs:7-8`:
   ```rust
   #[path = "../../src/source_census.rs"]
   mod source_census;
   ```
   The census is declared at `main.rs:221`. No shard root declares it, so the
   module cannot be moved to a shard without duplicating that `#[path]`.
2. **`main.rs` is a cargo target only by AUTO-DISCOVERY.** `crates/engine/Cargo.toml`
   declares exactly **four** `[[test]]` blocks — `integration_2`, `integration_3`,
   `integration_4`, `integration_5` — and `integration` is not among them. It
   exists because `autotests` is left on.

That second fact is guarded, which I initially got wrong by reasoning from the
guard's *name* rather than reading its predicate.
`crates/engine/tests/integration/no_top_level_test_binaries.rs` (in
`fn shard_roots`, ~lines 49-62) asserts `autotests != Some(false)` with a message
naming the exact failure mode. Registered at `shard_4.rs:411` (target
`integration_4`) — the only placement that works.

**Phase-2 action:** none required. This is documentation the census's own module
header should carry so a later phase does not re-derive it.

---

## (b) CORRECTED — phase 2 routes a WRITE authority, and there are TWO out-of-crate writes, not one

**The correction.** My carried note read: *"`engine-wasm/src/lib.rs:4323` is a
mutation, confirmed twice as the only raw `StackEntry` controller write in the
whole workspace."* **That is wrong.** There are two.

### Write 1 — named in the census, fail-open by declaration

`crates/engine-wasm/src/lib.rs:4323`:
```rust
let entry = state.stack.front_mut().expect("legacy Ready has a stack entry");
let source = entry.source_id;
entry.controller = PlayerId(0);
```
Inside `#[cfg(test)] mod restored_card_db_requirements_tests`, a legacy-state
fixture builder. The census header documents it at `:165-180` as a real bypass,
deliberately not exempted, direction **fail-open**, closed by privatization.

### Write 2 — NOT named anywhere. NEW.

`crates/engine/tests/integration/cr733_resolved_stack_push.rs:230`:
```rust
let mut stranger = push.clone();
stranger.entry.controller = PlayerId(99);
```
`push` is a `ResolvedStackPushCommand`, whose field is
`pub entry: Box<StackEntry>` (`crates/engine/src/types/resolved_commands.rs:1378`).
**Integration tests compile as a separate crate**, so once the field is private
this fails to compile exactly as write 1 does.

### Why both earlier confirmations missed it — the lesson, not the coordinate

The census's writer key walks `engine/src` plus three crates' `src`. The header's
completeness sweep covered *"the `src` of all thirteen non-walked workspace
crates"*. **`crates/engine/tests/` is neither.** It sits in the seam between the
two populations, so the header's sentence is **literally true as scoped** while
reading as completeness.

Both of my "confirmations" measured `src` trees. **Two measurements that share a
blind spot are not two independent confirmations** — the count of confirmations
says nothing about their independence. That is the carried lesson; the coordinate
is incidental.

### A third site that is NOT a write — verified, agree with the exemption

`crates/engine/src/game/replacement.rs:8509` — `entry.controller = controller`.
**Not a `StackEntry`.** Verified in situ: `entry` is bound by
`state.liminal_entries.get_mut(&entrant)`, its `.kind` is a `LiminalEntryKind`,
and the sibling line at `:8508` writes `projected.controller` on a projected
card. Correctly carried in the census's `WRITER_KEY_TYPED_EXEMPT` (at `:367-378`)
as the receiver-name whitelist's **one named false positive**, adjudicated rather
than pattern-refined, because excluding it needs type information a source
census does not have.

### THE SEAM IS NOT A ROOT GAP AT ALL — it is a ROOT-INDEPENDENT NEEDLE-SHAPE gap. SIZE THIS FROM THE COMPILER, NOT FROM ANY FIGURE IN THIS FILE

> **WITHDRAWN 2026-11-06 at `dd79388be` — every cardinality in this subsection is
> falsified, including the ones that survived two rounds of correction.** The
> header previously read *"[168, 219] sites across ≥80 files"*. Do **not**
> reinstate 168, 219, 494, 419, 80 or 67, and do not reinstate my 214 or the
> executor's 208 either; those two were left deliberately unreconciled because
> nothing turned on them. **Phase 2 sizes this class from the compiler's own error
> list** (one of charter claim 7's two routes — the field rename fails `E0560` on
> a literal naming the field; privatization fails `E0451` on construction from
> another crate and `E0616` on a private *access*). A text sweep cannot do it, in
> either direction: it over-reaches inside the declaring crate, where privacy does
> not bind at all.
>
> The authoritative statement now lives in the census's own rustdoc, as a
> **count-free residual** — search
> `crates/engine/tests/integration/stack_entry_controller_classification_census.rs`
> for the residual beginning *"CONSTRUCTION OF THE GOVERNED FIELD IS OUTSIDE EVERY
> KEY"*. Prefer that text over this file: it is frozen phase-1 content, it names
> both spellings, and it asserts no number. This file's prose below is kept for
> the *reasoning*, which still holds; its arithmetic does not.

**Read this subsection before the table below it.** The figure moved **six** times
(110 → 111 → 112 → 168 → 214/208 → withdrawn) and the corrections changed the
*kind* of defect twice, not just its size. Derive from the **mechanism**, never
from a root list — and, after this many revisions, state the rule and stop
producing counts.

**The mechanism: is this a separate crate from the one declaring `StackEntry`?**
`StackEntry` is declared in `crates/engine/src`. Privacy binds in every other
crate — which includes every `tests/` target, every `src/bin/` target, **and the
ordinary `src/` of every other workspace crate.** That last class is the biggest
after `tests/` and is the one four successive measurements missed.

| | literals | naming `controller:` | files |
|---|---|---|---|
| **separate-crate targets** — privacy BINDS, `E0451` | ~~219~~ | ~~**168**~~ | ~~**80**~~ |
| engine lib's own crate (`crates/engine/src` excl. `src/bin`) — privacy does NOT bind | ~~494~~ | ~~419~~ | ~~67~~ |

**Every cell above is struck and none is to be used.** The sweep that produced
them, `\bStackEntry\s*\{`, is wrong on **two axes at once and in compensating
directions**, which is why the totals looked plausible through two rounds of
correction:

- it counts **in** what it should not — return-type position is a function
  signature plus its body brace, not a literal, and in `crates/` those positions
  outnumber the literal-construction population. (**No numeral here, deliberately.**
  I first wrote "52 such positions" and that figure was falsified the moment it
  was written: the predicate matches the prose stating it, so the count read 51 at
  the phase base, 52 at the round-4 candidate and 53 once the sentence existed.
  A snapshot that its own statement invalidates is repaired by restating it over
  the mechanism, never by bumping the numeral.);
- it counts **out** what it must include — the **field-init shorthand** spelling,
  a bare `controller` with no colon *and* no dot, which escapes both
  `.controller` and the obvious `"controller:"` repair.

A figure wrong twice in compensating directions is worse than one wrong once: the
plausibility is precisely what stops the audit. Keep the row structure (the
*two-population* distinction is the durable part — privacy binds in one and not
the other) and get the numbers from `cargo check` after the change, not from here.

Separate-crate half by root class: `tests/` **111**, **other crates' `src/`
56**, `src/bin/` **1**. Workspace total ~713 literals.

**THERE IS A THIRD SPELLING, AND IT ESCAPES THE OBVIOUS REPAIR.** Rust's
field-init shorthand names the field with **no colon**:

```rust
// crates/phase-ai/src/test_support.rs:129
StackEntry { id, source_id: source, controller, kind: … }
```

Measured: **42** shorthand constructions in separate-crate targets across 35
files, **38** in the engine lib, **8** of them inside `phase-ai/src` — a walked
root. A bare `controller` has **neither a dot nor a colon**, so it is invisible
to `.controller` *and* to a `"controller:"`-keyed fix. **Any key or declaration
must name BOTH spellings; one naming only the colon form installs a fresh blind
spot in the act of declaring the old one.**

**DO NOT TRUST ANY NUMBER IN THIS SECTION, INCLUDING THE ONES ABOVE.** Six
figures from five text instruments — 110, 111, 112, 168, 214, 208 — with faults
on **both** axes:

- *reach* faults: sample-shaped populations (see below);
- *predicate* faults: `\bStackEntry\s*\{` also matches **`-> StackEntry {`** (a
  function signature plus its body brace — **52** occurrences in `crates/`, so
  every figure taken that way counted function bodies as literals); and a
  one-pass `re.sub(r"\{[^{}]*\}", …)` brace-flattener collapses a brace-free
  literal to `{}` and silently drops every shorthand hit in it.

If you take a count, exclude `-> StackEntry {`, iterate the brace-flattener to a
fixed point, and count both spellings. Better: **do not take a count.** State the
rule over the mechanism; a claim stated over the mechanism needs no cardinality
and cannot be falsified by the next sweep.

**One thing only the compiler settles, and it is moot for a rule-shaped claim:**
whether a separate-crate literal that does *not* name the field (functional
update, `..base`) also fails. Do not resolve it from memory. Separately measured:
**zero** pattern-position occurrences binding the controller anywhere in
`crates/`, so no `E0026`/`E0027` phase-1 escape of the kind claim 1 warns about
is visible.

### THIS IS A NEEDLE-SHAPE GAP, NOT A REACH GAP — verified in the census, not inferred

- `READER_NEEDLES` are all accessor **call** spellings; `WRITER_NEEDLE` is
  `.replace_controller(`.
- `raw_write_occurrences` (census `:724`) and `defining_module_occurrences`
  (`:790`) both scan `code_half.find(".controller")` — **they require a dot.**
- A struct literal is `controller: P0`: **no dot, no `=`.**
- Census patterns keyed on a `"controller:"`-shaped field init: **ZERO**
  (`grep -cE '"controller:'` returns 0).

**So no census key sees struct-literal construction ANYWHERE — including inside
the four walked roots.** Construction sites occur in `phase-ai/src`
(`policies/self_protection_classify.rs` and `planner/mod.rs` both carry them),
which the census **does** walk — so walking more files cannot close this.
**Root-independent.** (This previously read "11 of the 168"; the cardinality is
withdrawn, the root-independence is not. The claim needs only *one* site inside a
walked root to hold, and both files above supply one.)

The header already declares the structurally identical gap for *reads* at
`:183-197` — *"the reader key is keyed on the accessor's method-call spellings,
so a bare `entry.controller` read ... is invisible to the key"*, *"**Cause:
NEEDLE SHAPE, not reach** — the key does walk these files. Direction:
fail-OPEN"*, and *"that tension was previously undeclared."* **The construction
class has exactly that cause and no bullet.**

### The superseded figures, kept as a warning

Counting *writes* was the wrong class, and that is the real finding here.
Privatization breaks **struct-literal construction** too: a literal naming a
private field is `E0451` from another crate, exactly as a write is `E0616`.

**Four successive figures, every one wrong, and the predicate was never the
reason:**

| figure | population it swept | what it missed |
|---|---|---|
| **110** | `engine/tests` + `phase-ai/tests` — two roots, agreed by two instruments | everything below |
| **111** | + `state-codec/tests` | still test-root-shaped |
| **112** | + `crates/engine/src/bin` | still test-root-shaped |
| **168** | derived from the separate-crate **property** | ~~"—"~~ — **this cell said "nothing" and was wrong.** It missed field-init shorthand entirely, and counted 52 `-> StackEntry {` return-type positions as literals. A figure derived from the right *property* is still only as good as its *needle*. |
| **214 / 208** | mine and the executor's re-derivations | left deliberately unreconciled; superseded by withdrawing the count altogether |

**Why it failed four times in the same direction.** `cr733` arrived *with a
location* — a test root — and **the location silently became the population.**
Every correction stayed test-root-shaped (`tests/` → `state-codec/tests` →
`src/bin/`) while **56 sites sat in the ordinary `src/` of other crates**, which
is the *first* thing the separate-crate property yields. The 110-pair agreed
because the second sweep inherited the first's root list and re-ran only its
predicate, so it could not have disagreed about reach.

**The rule to carry: when a find arrives with a location, the location is a
SAMPLE, not a population. Re-derive the population from the MECHANISM before
extending the sample.** Checking the reach before the predicate is necessary and
was not sufficient — all four reaches were "checked", and all four were
sample-shaped.

**The contrast, so nobody over-scopes the other way — stated without arithmetic,
because the arithmetic was wrong:** naming sites inside `crates/engine/src` are
**NOT** in phase 2's breaking set for the *privatization* route — same crate as
the type, so privacy does not bind, and phase 3's widening (`E0308`) is what reds
those. A workspace-wide grep of the token therefore over-scopes phase 2's
privatization set by a large factor, because the declaring crate dominates the
population. The ratio this file used to quote (**~3.3–4.3×**) was computed from
the withdrawn figures and is withdrawn with them; the *direction* is the durable
part. **Note the asymmetry that makes this easy to get backwards:** the declaring
crate is out of scope for privatization but in scope for the charter's *rename*
route (claim 7(i), `E0560`) and for construction rewriting, which the charter
assigns to phase 2 regardless of whether privacy binds there. "Privacy doesn't
bind here" does not mean "phase 2 has no work here."

**The one instrument with no reach gap is the compiler.** Privatize behind a
scratch branch or a feature and read the `E0451`/`E0616` list. That is claim 1's
own first measurement. **Do it before sizing any work from the figures here,
mine included** — on the record above, a text figure for this class has been
wrong every single time it has been taken.

### A LIVE DEFECT in the census header that phase 2 must not inherit

`stack_entry_controller_classification_census.rs:224-227` currently reads:

> **Reads and raw writes in a test root.** Twenty-odd `StackEntry` members live
> under `crates/engine/tests/`, which the frozen scope admits only for this
> module and its `mod` line. Direction: **fail-open here, attributed** to phase
> 3's widening, which reds every one on the test target.

Two defects:

1. **The closure phase is misattributed.** Integration tests are a **separate
   crate**, so privacy binds: these are closed by **phase 2's privatization**,
   not phase 3's widening. The header applies exactly this reasoning elsewhere —
   for `engine-wasm:4323` it spells out that *"once the field is private, an
   out-of-crate assignment cannot compile even from a `cfg(test)` module"* — and
   it splits other bullets on the stated ground that *"WHAT CLOSES IT IS
   DIFFERENT"*. This root has the same divergence and did not get the same
   treatment. **A phase-2 planner trusting this bullet will not plan for the
   construction class at all.**
2. **"Twenty-odd" understates the class phase 2 trips over by roughly an order of
   magnitude**, and names a different class: "members" reads as reads/writes,
   while the population is dominated by **constructions**.
3. **The bullet is scoped to a ROOT (`crates/engine/tests/`) when the gap is
   ROOT-INDEPENDENT.** Even corrected in magnitude and attribution it would
   still be scoped wrong, because no census key sees construction in *any* root,
   walked ones included. **So the honest repair is a NEW residual bullet for the
   construction class, not a magnitude swap on this one** — written on the model
   of the header's own `:183-197` needle-shape bullet.

**ATTRIBUTION — the whole construction class is PHASE 2's, including the
declaring file's own literals.** Charter `:2217-2219`, verbatim:

> Every construction-site rewrite, **including the literals inside the type's
> declaring file that privacy never binds** → **phase 2**. The construction half
> of claim 1's pass-2 error list is handed over as a measurement, not discarded.

Do **not** split this class to phase 3. Phase 3's list at `:2220-2222` contains
no constructions (it is `StackResolutionEntryFence.controller`,
`StackEntryDisplay.controller`, the TS mirror, the frontend badge, the
out-of-engine `None` representations). A split to phase 3 conflates *what reds
it* with *which phase owns the rewrite* — a defect caught in a round-4 reviewer's
own prescribed repair, in the charter text.

**The mechanism distinction belongs INSIDE phase 2's half, and it is the thing
that bites:** privacy reds only the **separate-crate** constructions (`E0451`),
so **phase 2 cannot rely on the compiler alone** for the declaring-crate
literals. That is exactly why phase 2's **claim 7(ii)** (`:2338-2348`) proposes
extending claim 6(a)'s key to *"field-name occupancies in a **construction
position** in that file"*, conceding in the charter's own words that *"that key
as chartered is read-shaped and does not reach a literal."* **Phase 2 must plan
for both halves with different instruments: the compiler for the separate-crate
half, claim 7(ii)'s key for the declaring-crate half.**

**The two defects have DIFFERENT repair dependencies, and must not be bundled.**
The **attribution** fix needs **no figure at all** — it follows from the crate
boundary plus the header's own splitting logic, and is true at any magnitude, so
none of the figure churn above touches it. The **magnitude** fix needs the count,
which is the unstable half. A ruling that the magnitude is out of scope therefore
does not settle the attribution.

Whether repairing this is a phase-1 finding or phase-2 input was routed to the
Step 6 round-4 reviewer rather than decided by the orchestrator, who is the party
that would pay for the repair. **If it was NOT repaired in phase 1, phase 2 must
treat this bullet as known-false on both counts.**

### The residual phase 2 must resolve

**Claim 1 (`phase-charter-round-13:2291-2300`) offers only two buckets —
"construction" and "destructuring-read" — and has NO bucket for a WRITE.** Its
instrument is "the compiler's error list after privatization, classified", and
both writes above will appear in that list. So phase 2 needs:

- 4 constructor routings (per the existing count), **plus**
- 2 write-authority routings (`engine-wasm/src/lib.rs:4323`,
  `crates/engine/tests/integration/cr733_resolved_stack_push.rs:230`), **plus**
- a third classification bucket in claim 1's vocabulary, or an explicit statement
  that writes route through `replace_controller` and are counted separately.

A planner that inherits claim 1's two-bucket vocabulary unchanged will classify
two compile errors into buckets that do not fit them.

**Caution on the "2":** that figure comes from a **receiver-name** sweep plus a
tests/benches seam sweep, not from type information. I enumerated all 469 single-`=`
`.controller` writes in `crates/` and their ~80 distinct receiver tokens; the
overwhelming mass is `obj`/`object` (GameObject) and `tf`/`typed`/`filter`
(TargetFilter). Nothing else read as `StackEntry`-shaped. **But a write through a
differently-named binding would escape a name-based sweep, so treat 2 as a
measured LOWER BOUND.** The authoritative instrument is the one claim 1 already
names: privatize, then classify the compiler's error list. Do that before
trusting any figure in this section, including mine.

---

## (c) `fold_stack_entries` — an extraction that resolves privatization and the S-10 replica at once

- production `quick_state_hash` — `crates/phase-ai/src/planner/mod.rs:385`
- replica `replica_quick_state_hash` — `:3118`
- **the protected fold — `:3168`**, `entry.controller.hash(&mut hasher);`

Extracting `fn fold_stack_entries(&VecDeque<StackEntry>, &mut DefaultHasher)` into
production would collapse the replica to three lines and resolve privatization
simultaneously.

**Why phase 2 must face this rather than defer it.** `BUCKET_A_DECLARED[0]`
(census `:431-452`) declares `:3168` as deliberately NOT routed, because the
replica is the *instrument* for
`quick_state_hash_folds_the_controller_payload_not_the_option` — it folds the
`PlayerId` PAYLOAD directly, as production did before the accessor existed.
Routing it would make the replica fold `Option<PlayerId>`, the exact thing the
test exists to prove production does **not** do, after which the test passes for
the wrong reason. That declaration also records why it escalates: `cargo ai-gate`
stays deferred to parent-charter 3d **only** because this claim holds.

**The real design problem phase 2 inherits:** once the field is private, an
independent replica *in another crate* cannot read it at all. Phase 2 must either
expose a payload-level reader or move the replica into `engine` beside the type.
This is not a chore.

---

## (d) Re-key the V-28 fixture bound on a symbol, not a coordinate

V-28 has fired **five** times from prose edits alone as the fold coordinate moved
3044 → 3084 → 3115 → 3119 → **3168**. The fixture bound's rustdoc is at
`:2994-3022`; its regeneration command, **re-run at this candidate and returning
46**:

```bash
awk '/^pub fn quick_state_hash/,/^}/' crates/phase-ai/src/planner/mod.rs \
  | grep -vE '^\s*//' | grep -cE '\.hash\(&mut hasher\)|hash_rules_projection'
```

Raise the priority of a symbol-keyed re-key. Per the planner skill's rule —
*"prefer the formulation that stays true: a symbol name over a line number"* — a
snapshot falsified five times is repaired by **reformulating** it, not by
refreshing it a sixth time.

---

## (e) Any predicate keyed on a position inside a joined comment run must normalise the joiner

`tags_in_source` (census `:570-610`) joins a maximal whole-line comment run into
ONE tag using `comment_half(l).trim()`, which deposits a literal `// ` **inside**
the tag text at every wrapped line.

Measured in fix round 3: `derived_views.rs` and `stack.rs` wrap *between*
`shape ` and their backtick, so their joined text reads ``shape // `keyed(…)` ``.
A literal declaration-position rule **false-reds those two live tags**, and
`declared_closure_shape` was one re-wrap away from false-redding a canonical
`local` tag — the three `local` tags satisfied the un-normalised rule only
because their runs happen to wrap *before* `shape`.

Phase 1 fixed this with a shared `skip_comment_continuation`.

**GENERALISED after a SECOND instance in phase 1 round 20 — read this version,
not the joined-comment-run version above.** The hazard is not specifically about
joined comment runs. **rustfmt owns line boundaries, so ANY predicate keyed on a
LINE POSITION has a verdict that depends on formatting the author does not
control.** Two measured instances in phase 1, different shapes, same root:

1. *A position inside a joined comment run* — fixed by normalising the joiner's
   marker (`skip_comment_continuation`).
2. *A tag-to-member line window.* The census's `members_in_file` requires a
   classification tag to end on line `L` or `L-1` of its member. Round 20 routed
   an assertion's RHS to the payload reader, which made the call too long for one
   line; **rustfmt split the macro across four lines**, the reader needle moved
   down one, and the tag landed **two** lines above its member. Both paired arms
   redded — `every_population_member_carries_a_classification` (two unclassified
   members) and `no_tag_is_an_orphan` (two orphaned tags), the same two sites seen
   from each side.

**The window's strictness is deliberate, not a defect to repair** — a wide window
would let a tag claim a distant member. So the fragility is inherent to
line-adjacency keying and the mitigation is placement, not a looser predicate.
Round 20's repair: tag moved **inside** the macro call, immediately above the
needle line, at the needle's indentation.

**And the acceptance bar for such a placement is STABILITY, not tolerance.**
`rustfmt --check` exit 0 only shows the formatter accepted it once. What must be
established is that **rustfmt does not move the comment back out** — verified by
re-running the formatter and confirming the placement survives. A tag rustfmt
tolerates today and relocates on an unrelated `cargo fmt` months later would
re-break both arms silently, with nobody near the change that caused it.

### WHY THIS IS A PHASE-2 PROBLEM AT SCALE, not a phase-1 anecdote

**Phase 2 rewrites 631 constructions.** A construction rewrite changes a line's
length and can reflow it exactly as round 20's assertion reflowed. Phase 1 met
this class at **two** sites; phase 2's population is three orders of magnitude
larger. Budget for it:

- Expect reflow-induced tag/needle displacement as a **routine** consequence of
  rewriting, not an anomaly.
- **Run the census arms after `cargo fmt`, never before** — the pre-fmt layout is
  not the layout the arms will judge. Round 20's defect was reasoned away by
  inspecting the pre-fmt text, which is the one layout guaranteed not to be the
  final one.
- Where a rewrite forces a choice between preserving a **layout convention** and
  preserving an **instrument's fragment**, preserve the instrument. Round 20
  refused two alternatives on exactly this ground: binding the payload to a local
  would have dissolved the `Some(<payload reader call>)` fragment the register's
  own reason says carries the declared behaviour, and shortening the member name
  would have cost the `unwidened` marker that signals the phase-3 deletion
  obligation.

This is also phase 1's one deliberate *widening* of an admission. Its declared
residual hostile shape — a sentence ending in "shape" immediately followed by a
sentence opening with a backticked shape word — is **not present in the tree and
not planted**.

---

## (f) The clippy-coverage warrant — CORRECTED, and the unit semantics measured so phase 2 need not re-derive them

Review 19 returned a LOW against the orchestrator's clippy-coverage argument for
phase 1's span. **The conclusion held; the stated warrant did not license it.**
Recorded here because phase 2 will make the same argument over its own span and
the wrong warrant is the tempting one.

### The defective warrant, and why byte-identity is not coverage

The claim was that all 50 span files sat in units clippy-linted under
`-D warnings` at content **byte-identical** to the candidate, with `lib-engine`
among them. **A cache-reused clippy unit emits no diagnostics at all**, so
`-D warnings` cannot bite on it; byte-identity of the *inputs* therefore does not
establish that the unit was *linted*. Byte-identity answers "was this the same
code?", not "did a lint run over it?" — and only the second is coverage.

### The warrant that does hold, and it is a conjunction

1. **`test-lib-engine` genuinely compiled inside the measurement window** — proved
   by its cargo fingerprint directory's mtime falling in the window, not by the
   clippy log — **and it covers the whole lib under `cfg(test)`.**
2. **No changed line in the span sits inside a `cfg(not(test))` region.** The
   reviewer named the only three such regions in the engine lib and showed every
   changed hunk is outside them.

Limb 2 is what makes limb 1 sufficient, and limb 1 is what makes limb 2 relevant.
**Neither alone is a coverage argument.** Phase 2 must re-establish limb 2 over
its own span — the `cfg(not(test))` region set is a property of the tree, not of
the phase, so the three regions can be re-found, but "every changed hunk is
outside them" must be re-measured against phase 2's own diff.

### Clippy unit semantics, measured on a minimal replica — not reasoned about

Under this repo's pinned toolchain (`nightly-2026-04-19`, clippy 0.1.97), on a
purpose-built minimal crate:

| invocation | diagnostics on `src/lib.rs` | exit |
|---|---|---|
| `clippy --test <T> -- -D warnings` | **1** | 101 |
| `clippy --all-targets -- -D warnings` | **2** | 101 |
| `clippy --lib -- -D warnings` | **1** | 101 |

Two consequences, both counter-intuitive enough to be worth the replica:

- **`--test <T>` DOES lint the package's lib non-test code with the deny
  applied.** It is not a test-binary-only invocation.
- **`--lib` MISSES `#[cfg(test)]` code**, so a lib whose logic lives in inline
  test modules is under-linted by `--lib` and by `--test <T>` alike. This is the
  gap that left **6 of 50** span files unlinted by every leg of rounds 10–16 — four
  `#[cfg(test)]`-gated lib modules plus two integration files registered only in
  shard files and absent from `main.rs`.

**Clippy fingerprints are PER-UNIT.** This single fact resolved a 4x wall-clock
discrepancy across rounds 11/14/16 that had looked like a contradiction between
two measurements: round 11's 22m was both units cold after a rustc build, round
14's 1217s was the lib invalidated by a lib-file delta, round 16's 320s was the
test binary only. **The thing that needed a qualifier was the generalisation, not
either measurement.**

### The reach instrument, and the vacuous control to avoid

**Use cargo fingerprint unit names, windowed by time:**

```
find <target>/debug/.fingerprint -maxdepth 1 -type d -name 'phase-engine-*' \
  -newermt <start> ! -newermt <end> -exec ls -1 {} \;
```

This names the units actually compiled (`test-lib-engine`,
`test-integration-test-integration_2..5`, `bin-*`, `test-bin-*`), with the
out-of-window listing as its control.

**Do NOT grep the clippy log for span-file names as a reach control.** A clean
clippy run **names no files**, so that grep returns 0 whether or not the file was
linted — it is **vacuous in exactly the direction that matters**. The orchestrator
built precisely that control for the `--all-targets` leg (six file names, all
returning 0) and caught it before relying on it. **An instrument whose negative
result is indistinguishable from its positive result is not an instrument.**

---

## (g) The rename probe — the instrument phase 1 used, its reach limits, and ONE MATERIAL HOLE IT EXPOSES IN PHASE 2's CHARTERED PROOF

Phase 1 round 20 enumerated the raw-access population by **temporarily renaming
`StackEntry.controller` and building `--all-targets` over every locally buildable
member**, then partitioning the error list by code. This is the instrument phase 2
will reach for, so its limits are recorded here rather than re-derived.

Justification for using it at all: **every text instrument tried in this run was
wrong in both directions at once.** The most careful hand-built regex floored at
12 sites across 8 files; a reviewer's sweep said 57; the compiler found 96. The
57 was simultaneously over-admitting receivers (it could not see the receiver's
type) and under-counting the class by a third.

### The partition, with units stated

| code | class | whose |
|---|---|---|
| `E0609` | direct field access — read or assignment | phase 1's |
| `E0560` | struct-literal construction | **phase 2's** |
| `E0026`/`E0027` | destructuring pattern binding the field | a **read**, phase 1's |

**`E0609` has two legitimate units and they do NOT coincide:** 101 by **access**,
100 by **line**. rustc emits one diagnostic per access (file + line + column
range), and exactly one line carries two —
`cr733_resolved_stack_push.rs:141`, `assert_eq!(push.entry.controller, landed.controller);`.
Ordinary reads are 96 by access, 95 by line.

**`E0560` is 631 by access AND 631 by line — the units coincide**, because a
`StackEntry` literal names the field once, so zero lines carry more than one.
**Do not assume this property carries from one code to the other**; it holds for
constructions and fails for accesses.

### Phase 2's construction population, as sizing

- **631 constructions across 174 files in 9 roots.** The 174 is a printed
  `len(Counter(...))`, re-derived independently from the access set and the line
  set (174 both ways); the 9 is a printed `len(roots)` with the root strings
  listed, after an earlier eyeballed row-count was replaced.
- **No phase-fit consequence, and do not read it as a trigger.** Phase 2's
  **T1 = 1 unit**, so the T1∧T2 conjunction cannot fire however large T2 grows.
  T2 already fires on its own. This figure changes no verdict.
- **A path no earlier sweep produced:** `crates/engine/src/bin/resolution_face_census.rs`.
- **Errata E4 independently corroborated** — `phase-llm` does hold constructions,
  so the charter's "readers and no constructions" expectation for that crate is
  false and self-heals through its own compiler-forced clause.

### THE MATERIAL HOLE — read this before writing phase 2's verification plan

**`crates/engine-wasm/src/lib.rs` holds three constructions of the governed
field, and ONE OF THEM IS INVISIBLE TO EVERY HOST BUILD.** Measured at
`889a1ffcd`:

| coordinate | gated? |
|---|---|
| `:4069` (`controller,`, literal opened `:4066`) | no — host-visible |
| `:6888` (`controller: player,`) | **inside `#[cfg(all(test, target_arch = "wasm32"))]`, module attribute at `:6283`** |
| `:8835` (`controller: PlayerId(1),`) | no — host-visible |

The host rename probe found **two** of the three. The third is `cfg`-ed out on
every host target, so **it produces no diagnostic, and a host `E0616` green tree
is green while that site is unrepaired.** Phase 2's chartered completeness proof
is *"phase 2's `E0616` green tree over DIRECT FIELD ACCESSES"*, and **its reach
excludes target-gated code.** That is a genuine gap in the proof as written, not a
defect in phase 2's plan — the plan does not exist yet, which is why it is here.

Three things make it cheap to close rather than alarming:

1. **It is bounded, not open.** A bounded scan of that module (attribute located
   by content, body 1624 lines) returns **exactly one** governed line, **zero**
   raw reads and **zero** raw assignments, against a file-wide positive control of
   5 governed lines. So the gap contains one construction and nothing else.
2. **It is already declared.** Charter revision 1 §1's discriminator table names
   `:6888` in terms — all three of its `engine-wasm` coordinates verified sound at
   `889a1ffcd` by `git show`. The revision and the probe agree; the site is a
   **known declared site, not a discovery.**
3. **Phase 2 need only name it**, since the instrument that would otherwise find
   it does not exist on this host. Either add a `--target wasm32-unknown-unknown`
   leg, or carry the coordinate as an explicitly named member of the construction
   population with its own verification. **What phase 2 must not do is report a
   green host tree as the completeness proof without declaring this exclusion.**

### The limb-(iii) limit, which is the subtler one

**The probe enumerates ACCESSES. It cannot enumerate the type CASCADES those
accesses force**, because a cascade is a type consequence, not a field access.
Phase 1 learned this the expensive way: routing was complete by the error list,
and the type-checker then found **10** unrepaired cascade sites (9 `E0308` + 1
`E0277`) in a single helper whose return tuple had been widened.

**The generalisation phase 2 must carry: the probe's error list is a WORK LIST,
not a COMPLETION CRITERION. The completion criterion is the GREEN TREE.** This
*refines* phase 2's chartered proof rather than threatening it — a green tree
inherently covers cascades, because the tree cannot be green with one
unrepaired. **So do not "optimise" the green-tree criterion into an enumeration
of `E0616` coordinates.** The enumeration is how you find the work; the green
tree is how you know you are done. They are different claims and only the second
is a proof.

---

## Standing constraints phase 2 inherits

- **Term 6's disposition set is CLOSED AT FOUR**: shapes `terminal` / `keyed` /
  `local`, plus the **`delegated` PRECONDITION** — *not* a fourth shape. **This is
  a user decision.** `SHAPES` (census `:1650-1657`) excludes `delegated` in both
  spellings and **that absence is load-bearing and asserted**. A reviewer has
  already once proposed collapsing it in good faith; do not accept such a repair
  without surfacing it.
- **Two use-specific CR refusals, NOT number-bans.** `CR 613.1` is not authority
  for any **absence** decision (`613.1b`'s layer-2-**locating** use IS permitted).
  `CR 109.4` may not be cited as **narrowing** authority — its text opens *"Only
  objects on the stack or on the battlefield have a controller…"* and closes
  *"There are six exceptions to this rule:"*, so the "Only" cannot carry an iff.
  Verified narrowing authority is **CR 112.2**, whose controller clause is its
  **third and fourth sentences** (the first is about a spell's OWNER).
- **Charter revision requires surfacing to the user.** Budget, stated per loop
  because it is per loop and reading it as one global allowance is wrong: the
  **original charter's** review loop consumed all **4** of its rounds
  (`phase-charter-round-10-review-1` … `round-13-review-4`). **Charter revision 1**
  ran its own loop and consumed **3 of 4** — blocking series **2 → 2 → 0**, clean
  at cycle 3 — leaving **1 cycle in reserve**, deliberately unspent so a later
  blocker has somewhere to go. A *further* revision would open a *further* loop.
  **The governing revision is `phase-charter-revision-1-round-3`, which wins over
  the frozen charter wherever they disagree**; revision 1 and round 2 are
  superseded. Its five known non-blocking text defects are NOT repaired in the
  document — the corrected readings are in `phase-fit` Entry 151 and in
  `phase-1-fix-20-brief` §1, and one of them (§3.1a's mandate to enumerate the new
  reader's call sites in a rustdoc) **must not be complied with as written**,
  because an unarmed cardinality in a tracked file is the defect class this run has
  already paid for four times.
- **`client/public/card-data.json` is gitignored and not shared between
  worktrees.** Absent, two tests print a skip notice and report `ok`. **Zero
  failures is news, not green.** Pin one export by symlink and verify same
  inode + sha256 + zero porcelain delta.

---

## (h) THE PHASE SPANS FOUR PACKAGES. `cargo test -p phase-engine` VERIFIES ONE OF THEM.

**Added after review 21 (phase 1), whose first finding was that the orchestrator's
own round-20 completion gate measured one package of four. Read this before
writing phase 2's verification plan.**

Governed edits in this charter live in **four** packages, and `cargo test -p <pkg>`
selects **only that package's targets**:

| package | what lives there |
|---|---|
| `phase-engine` | 92 of the 96 phase-1 routed reads, in `crates/engine/tests/integration/` — itself **sharded into five test binaries** (`main.rs`, `shard_2..shard_5`) |
| `phase-ai` | **4** routed reads in `tests/ai_quality.rs` (`:2957,:3098,:3329,:3429`), roughly **50** more in `src/`, and **all three declared instruments** (`planner::tests` + `tactical_gate::tests`, which are LIB tests — `--test ai_quality` does not select them) |
| `engine-wasm` | three `StackEntry` constructions (**phase 2's own content**) and a routed write at `src/lib.rs:4327` |
| `state-codec` | measured empty for this phase |

**Two separate traps, each of which cost a gate run:**

1. **`cargo test` fail-fasts ACROSS test binaries.** Round 20's gate run 1 read
   `EXIT=101` plus `13589 passed; 1 failed` and concluded the suite had run. It had
   run **binary 1 of 13** — an unrelated stale-export failure in the lib binary
   stopped it before any integration shard started. **Use `--no-fail-fast`.**
2. **`-p <pkg>` selects one package.** Run 2 fixed trap 1 and still measured only
   `phase-engine`, leaving ~54 governed edits type-checked by the clippy
   `--all-targets` leg and **never evaluated**. Clippy proves the tree
   type-checks; it cannot distinguish an assertion that holds from one that does
   not.

**The verification legs phase 2 must name explicitly** (all four measured green at
phase 1's candidate `72ca52c41` — cite as measured, not as assumed):

```
cargo test -p phase-engine --no-fail-fast        28784 passed / 2 failed *
cargo test -p phase-ai --test ai_quality            45 passed / 0 failed
cargo test -p phase-ai --lib                      3135 passed / 0 failed
cargo test -p engine-wasm                           97 passed / 0 failed
```

`*` both failures are the **stale gitignored `client/public/card-data.json`**,
proven out of span — `canonical_name_is_a_fixed_point_on_every_printed_name`
(`expected adjacently tagged enum TurnSegment`) and
`giada_metallic_mimic::entry_projection_coverage_over_the_export` (`unknown
variant FlipCoin`). **Expect exactly those two and no others; a third is real.**

**A phase-2-specific warning about `engine-wasm`.** Phase 2's chartered proof of
completeness is an `E0616` green tree, and `cargo test -p engine-wasm` runs the
**host** target. `crates/engine-wasm/src/lib.rs`'s `#[cfg(all(test, target_arch
= "wasm32"))] mod tests` spans `:6287-7912` in phase 1's candidate, so the
construction at `:6892` is **invisible to a host build** — a host `E0616` green
tree is green while that site is unrepaired. That is §(g)'s MATERIAL HOLE, and
`cargo test -p engine-wasm` passing does **not** close it. Bounded: one governed
line, 0 reads, 0 assignments.

**The generalisation worth carrying past this charter:** a count keyed on one
binary's or one package's output needs a companion control that the unit in
question **emitted output at all**. Without it, a non-measurement and a regression
are indistinguishable — in run 1 a counter reading `1` where `14` was expected was
nearly filed as twelve regressions when it was in fact a binary that never ran.
**Print the enumeration of what ran; never assert its count.** Run 2's script
asserted `integration_binary_ran` *"MUST be 1"* for a suite sharded into five.

==========================================================================
§(i) — ADDED AT PHASE 1 ROUND 23. The census no longer names any `E0616`
member, and that is deliberate. SIZE THE LIMB FROM THE COMPILER.
==========================================================================

Until round 23 the census header told you that phase 2's `E0616` limb had two
named members:

  - `engine-wasm/src/lib.rs:4323`, `entry.controller = PlayerId(0);`
  - `engine/tests/integration/cr733_resolved_stack_push.rs:230`,
    `stranger.entry.controller = …`

**Both were false at phase 1's closing candidate, and phase 1 is what falsified
them.** Round 20's commit (`72ca52c41`, inside phase 1's span) routed both
through `replace_controller()`. Measured at `44481c5a7`:

  `git grep -F '.controller' -- crates/engine-wasm/src`
      -> 3 lines, ALL `object.controller` / `objects[*id].controller`
         (i.e. `GameObject`). **Zero `StackEntry.controller` accesses.**
         Control `.controllerZZ`, same scope and flags -> 0.
  `git grep -F 'stranger.entry.controller' -- crates/engine/tests/`
      -> only the census's own quotation of it. The real write is
         `cr733_resolved_stack_push.rs:243  stranger.entry.replace_controller(PlayerId(99));`

So **privatizing the field reds neither** — both are method calls now.

**WHAT ROUND 23 PUT IN THEIR PLACE, AND WHY IT IS NOT A FIGURE.** The bullet now
states only the MECHANISM — a raw write of the governed field joins the
separate-crate half as an **access** rather than as a construction, so
privatization reds it **`E0616`** and not `E0451`, which is errata **E2a**'s
measured distinction and is what makes a write phase-2 **collateral** rather than
phase-2 **scope** — and it asserts **no population figure at all**, with the
reason stated at the site.

**This is your instruction, not an omission.** Size the `E0616` limb **from the
compiler**, by your claim-7 route, at YOUR phase base. Do not inherit a number
from the census, from this file, or from any round's prose. Two named members
whose measured membership turned out to be zero is precisely the mis-sizing a
transcribed figure hands a planner, and it is the reason the figure is gone.

The construction limb is unaffected: **`E0560` = 631**, measured by the rename
probe, and that is phase 2's scope proper.

**One live member of the write class to expect rather than be surprised by:**
`engine-wasm/src/lib.rs` carries a routed write
(`entry.replace_controller(PlayerId(0));`) inside `#[cfg(test)] mod
restored_card_db_requirements_tests`. Resolve it **by module name**, not by
coordinate — the census's own re-anchoring uses the module for exactly this
reason.

---

§(j) — ADDED AT PHASE 1 ROUND 23. The workspace set a `game_state.rs` change
invalidates, measured twice, named rather than counted.

Phase 1's last two completion gates both touched
`crates/engine/src/types/game_state.rs`. Both re-checked **the same eleven
crates by name**, under `clippy --workspace --exclude feed-scraper --all-targets
--keep-going -- -D warnings`:

```
phase-engine  phase-ai  draft-core  lobby-broker  state-codec  manabrew-compat
seat-reducer  phase-llm  draft-wasm  engine-wasm  phase-server
```

That is effectively the whole workspace. **Phase 2 touches the same file and
makes the field private, so expect this full set — not a subset — and do not
scope phase 2's clippy verification below `--workspace`.** Round 21's delta was
two *test* files and re-checked **2** units; the moment `game_state.rs` is in the
delta the figure is 11. Both figures are correct for their deltas, which is the
point: the unit count is a property of what you changed, so **predict it from
your own delta rather than inheriting either number.**

Two practical consequences for the verification plan:

- **`checked_units=0` is a cache hit reading as a pass, never a pass.** The check
  worth writing is not the count but *whether the package you changed is among
  the named units* — for phase 2 that is `phase-engine`, and its presence is what
  establishes that the downstream set was genuinely re-linted. A count alone
  cannot distinguish eleven real units from eleven trivial ones.
- **Pair wall clock with the reach list before reading a fast run as warmth.**
  Round 23's clippy took 2740s against round 22's 3875s and the engine suite 4080s
  against 6075s, with the *identical* eleven units and identical 13 reach entries
  (12 test binaries + `Doc-tests`). A faster run with an identical reach list is a
  warm target dir; a faster run with a shorter one is a finding. Phase 2's delta is
  far larger, so its first gate will be cold — **state the expected cost in writing
  before taking the measurement**, per the standing rule in §(f), so a sub-minute
  exit is read as a fingerprint anomaly rather than as good news.

One instrument note that phase 2 can reuse directly: keep each round's
machine-written gate summary **on disk as figures**, not as prose describing them.
Round 23's gates were readable as evidence precisely because round 22's raw
summary was still there to diff against — the delta was provably incapable of
moving a test total, so the identical result was the confirmation and *any* change
would have been the finding. Phase 2's deltas will move totals, which makes the
retained baseline more valuable, not less: it is the only way to attribute a
movement to a cause.

§(k) — ADDED AT PHASE 1 ROUND 24. The census carries a stale DESCRIPTIVE clause
about another file's tag wording. Substantive claim intact; repair it inside the
mandated whole-bullet edit rather than as a separate round.

Phase 1 round 24 repaired `crates/engine/src/ai_support/mod.rs`'s classification
tag head, which formerly read *"THE ONE absence=true tag in this phase"* and now
reads *"THE ONE tag in this phase whose absence field is asserted true"*. The
reason for the repair: the old head carried **2 occurrences on 1 line** of
`absence=(TRUE|true)` while claiming to avoid the lowercase token — a tag that
contradicted itself on the occurrence axis.

`stack_entry_controller_classification_census.rs`'s reach-guard comment still
describes that tag as *"the tag that declares itself THE ONE absence=true tag in
this phase"*, a spelling the tag no longer uses.

**The census's substantive claim is TRUE, and the repair made it true for a
better reason — do not "fix" it by weakening it.** Measured at
`0ae69683c` over exactly the four walked `reader_roots()`
(`crates/engine/src`, `crates/phase-ai/src`, `crates/manabrew-compat/src`,
`crates/phase-llm/src`):

```
alternation  absence=(TRUE|true)   -> 1 matching line, 1 OCCURRENCE
                                      in crates/engine/src/ai_support/mod.rs
pattern-only control absence=(MAYBE|maybe) -> 0        (fires correctly as empty)
sub-pattern control absence=(TRUE|n/a)     -> 24 files (fires)
```

Before round 24 the same alternation returned **1 matching line but 2
occurrences**, so the census's "ONE" held only by *line coincidence*. It now
holds on the **occurrence** axis. That was the entire point of the finding.

**What phase 2 must do with it.** The governing charter
(`phase-charter-revision-1-round-3`, `### 3.3 The census: it must change, and the
mandated edits are keyed to WHOLE bullets`) already requires phase 2 to rewrite
census bullets. Fold the clause repair into that edit. Two constraints:

1. **Do not touch the `absence=TRUE` FIELD in `ai_support/mod.rs`.** The field is
   what `is_absence_true_head` screens and what the round-23 reach guard counts.
   Round 24 deliberately reworded only the head's *prose* for exactly this
   reason: editing the field would move the census population inside what is
   presented as a prose repair. Phase 2 inherits that boundary.
2. **Re-anchor by content, not by spelling.** The defect class here is a document
   transcribing another file's wording. State the *property* (one tag in the
   phase asserts the absence field true, and the arm's population is that one
   head) and name the regenerating `git grep` command. A restatement that quotes
   the new wording verbatim just resets the clock.

**Why it was declared rather than repaired in round 24:** editing the census
forces a full `phase-engine` recompile, and the stale clause is descriptive prose
about another file's wording — not a claim the arm's verdict relies on. Round 24
was a four-file comment-only round and widening it to a fifth file would have
bought a multi-hour gate for a prose fix with no behavioural reach.

**The arithmetic phase 2 must not disturb.** `CTRL ` over the four walked roots
is **150 OCCURRENCES** (142 reads + 8 writes) at both `de169e6ae` and
`0ae69683c`; control `CTRLZZ ` → 0. Round 24 edited text *inside* the screened
tag-head family and held that total exactly. Phase 2 will change it legitimately
— but **measure it before and after and state the intended delta in advance**,
because an unintended move is otherwise indistinguishable from an intended one.

§(l) — ADDED AT PHASE 1 ROUND 26. **§(h)'s PACKAGE TABLE IS SHORT BY TWO, AND SO
WERE EVERY GATE RUN IT GOVERNED. THE PHASE SPANS FIVE PACKAGES, NOT FOUR.**

Read this together with §(h), which it corrects. §(h) was itself added after
review 21, whose first finding was that the orchestrator's gate measured one
package of four. The same defect recurred one level out, in the section written
to prevent it, and it survived rounds 21 through 26.

**Measured at phase 1's candidate `fc8cf4fd8`:** `git diff --name-only
85a8d7ee5..fc8cf4fd8 | awk -F/ '{print $2}' | sort -u` yields **five** packages:

```
engine            engine-wasm       manabrew-compat       phase-ai       phase-llm
```

§(h)'s table lists `phase-engine`, `phase-ai`, `engine-wasm`, `state-codec`. Two
errors, in opposite directions:

- **`state-codec` is in the table and is NOT touched by the phase.** It is item
  (n) of the review disclosures — a `StackEntry` **construction** in
  `crates/state-codec/tests/integration/full.rs` (5 `StackEntry` occurrences),
  which is **phase 2's** population, not a phase-1 read. §(h) correctly annotates
  it "measured empty for this phase" and then counts it as one of the four
  anyway.
- **`manabrew-compat` and `phase-llm` are touched and absent from the table.**
  They are two of the census's **four walked src roots**, so reads were routed in
  them by design. The routings are in **production** code, not tests:

```
crates/manabrew-compat/src/lib.rs:3593      CTRL read 3 | absence=n/a | → StackObjectDto.controller_id
crates/phase-llm/src/game_decision.rs:176   CTRL read 3 | absence=n/a | → an LLM decision FINGERPRINT prompt
crates/phase-llm/src/render/game.rs:157     CTRL read 3 | absence=n/a | → `seat_label(PlayerId, viewer)`
```

**The consequence, which is the part phase 2 must not repeat.** `cargo test -p
<pkg>` selects only that package's targets — that is §(h)'s own trap 2. The
gate's four test legs named `phase-engine`, `phase-ai --lib`, `phase-ai --test
ai_quality`, `engine-wasm`. So these two packages' test suites were **never
executed by any completion gate in rounds 21–26**, and they are not small:

```
manabrew-compat   103 #[test] fns
phase-llm         204 #[test] fns
                  --- (control: phase-engine 28848, so the key fires)
```

**307 `#[test]` fns in two packages carrying production routings, type-checked by
the clippy `--workspace` leg and never run.** §(h)'s own sentence is the
indictment: *"Clippy proves the tree type-checks; it cannot distinguish an
assertion that holds from one that does not."*

**What bounds it.** CI runs them: `.github/workflows/ci.yml:270` is `cargo nextest
archive --profile ci --workspace --exclude phase-tauri`, and the workspace is
`members = ["crates/*"]` with only `client/src-tauri` and
`lobby-worker/broker-wasm` excluded. So this is a gap in **local acceptance
evidence**, not an unguarded tree — a wrong basis for *my* accept decision rather
than a defect that could reach main unnoticed. That distinction is why it is a
process finding and not a HIGH against the implementation.

**The corrected leg set phase 2 must name — SIX test legs, not four:**

```
cargo test -p phase-engine    --no-fail-fast
cargo test -p phase-ai --lib  --no-fail-fast
cargo test -p phase-ai --test ai_quality --no-fail-fast
cargo test -p engine-wasm     --no-fail-fast
cargo test -p manabrew-compat --no-fail-fast      <-- NEW, was never run
cargo test -p phase-llm       --no-fail-fast      <-- NEW, was never run
```

Plus `state-codec` **if and only if** phase 2 touches it — which it will, since
item (n)'s `StackEntry` construction is phase 2's content. Phase 2 is the phase
that makes the field private, so `state-codec`'s literal **must** be converted;
the moment it is, `cargo test -p state-codec` becomes a required leg rather than
a table row annotated "measured empty".

**The generalizable rule, and the only reliable way to build this list:** do not
enumerate packages from memory, from a prior round's table, or from the charter's
prose. **Derive the leg set from the diff**, every round:

```
git diff --name-only <base>..<cand> | awk -F/ '{print $2}' | sort -u
```

Then assert that every package in that output has a leg, and that every leg
corresponds to a package in it. Both directions matter: the first catches the
missing legs, the second catches `state-codec` sitting in the table untouched.
A hand-maintained package table drifts from the diff silently, and clippy
`--workspace` makes the drift invisible by turning up green.

**Leg results at `fc8cf4fd8` are being measured now and will be appended to this
section when they land** — recorded as measured, never as assumed, per §(h)'s own
standing instruction.

**LEG RESULTS AT `fc8cf4fd8` — measured, as promised above.** Both green:

```
cargo test -p manabrew-compat --no-fail-fast    103 passed / 0 failed   (303s)
cargo test -p phase-llm       --no-fail-fast    171 passed / 0 failed   (483s)
```

**And the ran-count exposed a second, smaller instance of the same class — read
this before writing phase 2's leg list.** `manabrew-compat` ran **103 of 103**
declared `#[test]` fns, so the occurrence key is sound. `phase-llm` ran **171**
against **204** declared. The 33-test gap is fully accounted for:

```
crates/phase-llm/src/draft_decision.rs    20 #[test]
crates/phase-llm/src/render/draft.rs      13 #[test]
                                          -- 33 = 204 - 171
```

Both sit behind phase-llm's `draft` feature (`[features] default = []`,
`draft = ["dep:draft-core"]`), which a bare `cargo test -p phase-llm` does not
enable — and neither does CI's `--features engine/proptest`. Phase 1 touched
`game_decision.rs` and `render/game.rs`, **not** either gated file, so the unrun
33 cover code outside this phase's span and the legs are a genuine pass for
phase 1's purposes. Recorded because the rule generalizes:

**A `#[test]` count is an UPPER BOUND on what a default-feature run executes,
never an expected equality.** Compare the declared count against the verdict
line's ran-count every time; a silent shortfall is a feature gate, and a feature
gate is invisible to both the exit code and the `test result: ok` line. If phase
2 or a later phase routes anything inside a feature-gated module, its leg needs
the feature named explicitly (`--features draft`, or `--all-features`), because
no leg in the standard set will reach it.

This is the same defect shape as the missing packages above, one level down: the
first was "a package with no leg", the second is "a leg that does not reach part
of its own package". Both are found the same way — **by comparing a declared
population against what the instrument actually executed**, never by reading the
instrument's exit code.

================================================================================
§(m)  WHAT ROUND 27 AND ITS GATE ESTABLISHED FOR PHASE 2
       (measured at CANDIDATE 9469a6cc33225c9349f164ede5c04bf54f903071)
================================================================================

--------------------------------------------------------------------------------
(m.1)  THE CENSUS'S src-ROOT WALK, MEASURED — one production call site sits
       outside it, and it is the WRITE authority. (This heading replaces one
       that read "COVERS EVERY PRODUCTION CALL SITE", which was false; see
       (m.1b) for what went wrong and why the correction matters to phase 2.)
--------------------------------------------------------------------------------

`by_default_controller` at the candidate, all three labels present:

  whole repo / whole `crates/`   241 occurrences, 235 call sites, 85 files
  four walked census roots       132 occurrences, 128 call sites, 36 files
  residue outside those roots    109 occurrences,                 49 files

The whole-repo and whole-`crates/` figures are identical — no occurrence lives
outside `crates/`. The 6 non-call occurrences are enumerated rather than
inferred: a comment at `game/layers.rs:3811`, a doc line + a `mod` name + a
test-fn name in `types/game_state.rs`, and two in the census file.

**All 49 residue files are under a `tests/` directory** — established by
membership with `comm` on the two file sets, not by subtracting their sizes, with
the subset control (roots ⊆ all) returning empty. 48 are in `crates/engine`, 1 in
`crates/phase-ai`.

--------------------------------------------------------------------------------
(m.1b)  THE CORRECTION — I measured ONE MEMBER of a FOUR-MEMBER FAMILY and
        labelled the result as a property of the family.
--------------------------------------------------------------------------------

Everything above is keyed on `by_default_controller`, which is ONE of four
accessors the census itself names at census:84-86 as its
`EXEMPT_DEFINING_MODULE` bodies:

  by_default_controller                    game_state.rs:21853  read, Option
  controller_for_unwidened_representation  game_state.rs:21930  read, PlayerId
  controller_for_unwidened_instrument      game_state.rs:22024  read, PlayerId
  replace_controller                       game_state.rs:22074  THE SOLE WRITE

Family reach at the candidate, whole `crates/` vs the four walked roots:

  by_default_controller                     241 / 132   residue 109
  controller_for_unwidened_representation    16 /  12   residue   4
  controller_for_unwidened_instrument        13 /   7   residue   6
  replace_controller                         27 /  14   residue  13
  family FILES                               92 /  42   residue  50 files

Of those 50 residue files, 49 are under `tests/` and **ONE IS PRODUCTION CODE:
`crates/engine-wasm/src/lib.rs`**, holding `replace_controller` at `:4327`.

So the four-root walk covers every production call site in the family EXCEPT
that one — and the member it misses is the write authority, the most
load-bearing one. The site is declared (census rustdoc `:509`, `:517`, plus the
site's own "the authority's own DEFERRED(phase 4) population" comment), so the
disposition is sound; the INVARIANT I wrote was not.

**Two notes phase 2 must not inherit wrong.** First,
`controller_for_unwidened_representation` and
`controller_for_unwidened_instrument` return a bare `PlayerId`, NOT an `Option`.
The identity warrant that makes phase 1 verdict-identical — "the accessor
returns `Some(self.controller)` unconditionally, so routing widens rather than
substitutes" — describes `by_default_controller` only. Any phase-2 reasoning
that leans on that warrant must first establish which accessor the site calls.
Second, the whole phase-1 change in each small span package is a single line and
none of the three calls `by_default_controller`:

  engine-wasm/src/lib.rs      entry.controller = PlayerId(0)
                           -> entry.replace_controller(PlayerId(0))
  manabrew-compat/src/lib.rs  encode_player_id(entry.controller)
                           -> encode_player_id(entry.controller_for_unwidened_representation())
  phase-llm/src/game_decision.rs, render/game.rs   entry.controller (x2)
                           -> entry.controller_for_unwidened_representation()

That is exactly why a reach key on one name could not see them. **When phase 2
measures `E0560` reach, key it on the FIELD and on every family member, and
state which key produced each figure.**

--------------------------------------------------------------------------------
(m.1c)  WHAT THIS MEANS FOR PHASE 2
--------------------------------------------------------------------------------

Earlier framings of this residue as a "DEFERRED(phase 2) hole of ~108
occurrences across 49 files" should be discarded — but so should the stronger
reassurance that briefly replaced them. The live phase-2 hazard is this:
**the residue is 49 test files plus one production write site, and phase 2 makes
the field private.** An `E0560`/`E0451` break lands in test files as readily as
in `src`, and those 49 files are exactly the population no census key walks. So:

  - Phase 2's leg set must run TEST TARGETS, not only `--lib`. This is the same
    defect as §(l)'s, arriving from the other side: §(l) was about packages with
    no leg, this is about files no *key* walks within a package that does have
    one.
  - If phase 2 extends the census, decide explicitly whether its roots grow to
    include `tests/`, and record the decision either way. Silently keeping four
    `src` roots while privatizing a field whose remaining raw uses are all in
    tests would leave the instrument pointed away from the breakage.

Regenerate rather than trusting the figures above:
  git grep -oE 'by_default_controller' <rev> -- crates | wc -l
  git grep -lE 'by_default_controller' <rev> -- crates/engine/src crates/phase-ai/src \
        crates/manabrew-compat/src crates/phase-llm/src | sed 's/^[0-9a-f]*://' | sort

--------------------------------------------------------------------------------
(m.2)  RETRACTION — a figure triple that reached two artifacts and reproduces
       nowhere.
--------------------------------------------------------------------------------

**THE RETRACTION PRINTED HERE WAS ITSELF WRONG AND IS WITHDRAWN. The triple
"whole `crates/` 237/241, four walked roots 129/132, difference exactly 108" IS
CORRECT — the key is `-w` (word boundary), which the retraction never tried.**

  git grep -o -w -e by_default_controller <rev> -- crates      -> 237
  git grep -o -F -e by_default_controller <rev> -- crates      -> 241
  git grep -o -w -e by_default_controller <rev> -- <4 roots>   -> 129
  git grep -o -F -e by_default_controller <rev> -- <4 roots>   -> 132
  237 - 129 = 108, and 241 - 237 = 4 — the 4 being three trailing-word-char
  occurrences (`mod by_default_controller_accessor_family` and its doc
  reference, plus one test fn name) and one leading-word-char occurrence
  (`…_reverts_a_stolen_permanent_to_its_by_default_controller`). All four
  enumerated, so the gap is named rather than inferred.

**So for phase 2 the figure to carry is the executor's, under `-w`.** Both the
`-w` and `-F` pairs are legitimate; they answer different questions and must
never be mixed inside one comparison. Use `-w` for "how many times is this
symbol used" and `-F` for "how many times does this string appear anywhere,
including inside longer identifiers".

Provenance, because the mechanism is the transferable part: the round-27
executor observed that an earlier reach figure had been printed with no scope
label and supplied the triple as the correction. Diagnosis right, figures right.
The orchestrator then "could not reproduce" the figures — having tried
all-occurrences and call-sites-only, and never word-boundary — and published a
retraction asserting they reproduce under "either key". **A refutation is a
measurement, and "I could not reproduce it" is a claim about MY instrument
before it is a claim about THEIR number.** A bare-word symbol count has at least
three natural keys and they differ here by 4 and 6; a two-key sample is not the
key space.

--------------------------------------------------------------------------------
(m.3)  SPAN AND CITATION FIGURES, CORRECTED AT THE CANDIDATE
--------------------------------------------------------------------------------

- **The phase span is 98 files, +8234/-493**, not the "+8005/-493" carried through
  reviews 23-27 (true at `fc8cf4fd8`, false after round 27).
- Derived consistency check worth keeping: 8005 + 258 - 29 = 8234 and cumulative
  deletions are UNCHANGED at 493, so **every line round 27 removed was a line
  this phase had itself added** — round 27 touched no pre-existing text.
- **CR citations on added lines over the four roots: 116 added lines / 18 removed,
  28 distinct numbers, 28/28 verify, and exactly ONE new to the codebase —
  `CR 603.7d-f`.** Earlier rounds were told "0 new"; that is false by one. The
  new citation verifies (603.7d @2627, 603.7e @2629, 603.7f @2631 in the copy
  with md5 `89cb0227aa6a4e0b2510e3b4c4e45cb2`), and CR 113.8's own closing
  sentence — "To determine the controller of a delayed triggered ability, see
  rules 603.7d-f" — corroborates the spelling. Phase 2 inherits this citation;
  do not re-derive it from the earlier, wrong spellings `CR 603.7a-c` /
  `CR 603.7a-b`, which exist nowhere in the tree.

--------------------------------------------------------------------------------
(m.4)  THE CONTROLLER-PRESENCE AUTHORITY, SETTLED — phase 2 must not re-litigate
--------------------------------------------------------------------------------

`crates/engine/src/types/game_state.rs:22105-22118` carries the ruling, and round
27 brought three dissenting comment sites into line with it:

  **CR 112.2** ("Every spell has a controller") + **CR 113.8** (the controller of
  an activated or triggered ability on the stack) are the PRESENCE/ABSENCE
  authority. **CR 102.2 / CR 102.3** define `opponent` as a relation between
  PLAYERS and are cited only for the 1b-vs-term-2 distinction — never for the
  absence verdict.

The model phrasing is at `crates/engine/src/game/triggers.rs:5778-5783`. Two of
the three repaired sites follow it; `game/engine.rs` attaches the same
disclaiming parenthetical to "vacuously true" rather than to "no OTHER seat", so
the three sites are not phrased alike even though none now misattributes.

Also settled, and useful when phase 2 resolves match sites: `ControllerRef` has
**16 variants** covered by **15 arms** in `stack_entry_controller_matches`, because
`TargetPlayer | TargetOpponent` share one arm via an inner or-pattern
(`crates/engine/src/game/filter.rs:5005`), and the match has no wildcard. The
same collapse is the file's idiom at many further sites — one of them collapsing
three variants with `DeclaredPlayer { .. }`. Regenerate with
`git grep -n 'TargetOpponent' <rev> -- crates/engine/src/game/filter.rs`.
**An arm key anchored on `Some(ControllerRef::` undercounts arms that share an
or-pattern** — it reads 15 against 16 variants and looks like a missing arm.

--------------------------------------------------------------------------------
(m.5)  TWO INSTRUMENT RULES EARNED THIS ROUND, for whoever measures phase 2
--------------------------------------------------------------------------------

1. **An empty input list makes a scoped command UNSCOPED.** Piping an empty file
   list to `xargs -0 git grep -oE <key> <rev> --` ran the grep with no pathspec
   and returned the whole-repo total (241) where the true answer was 0 in 0
   files. Use `xargs -r`, or assert the list is non-empty first. And make at
   least one control vary the SCOPE, not only the KEY — a key-only control cannot
   detect that the scope collapsed, since it matches nothing at any scope.
2. **A loop that prints a summary counter while its body errors produces a
   verdict, not an error.** A CR-verification loop reported `VERIFIED=27
   FAILED=1` — plausible, and naming a plausible culprit — while its body failed
   on nearly every iteration under this `grep` (ugrep 7.8.4 rejects some `-cE`
   forms and `grep -q -- '-'`). Per-number re-run: 28/28. Print one auditable
   line per item and derive any aggregate from the printed lines.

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

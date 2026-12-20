//! THE PHASE-1 POPULATION CENSUS for the controller-read hazard class: every site
//! that asks a question of a stack object's **by-default** controller carries an
//! explicit classification from a closed vocabulary, and **no classification means
//! red**.
//!
//! # Why a source census and not a type
//!
//! The alternative — a `ControllerAnswer`-style return type whose API admits only
//! the vocabulary's terms — makes terms 1 and 2's wrong spellings
//! unrepresentable, but an **assertion** (term 5) and a **propagation** (term 6)
//! are both legal uses of any wrapper, so it raises the floor on two of six terms
//! while adding a type every read must thread. It is recorded as a deferral, not
//! a silent omission. A per-site classification predicate meets the three
//! sharpness mutations below with **no count and no anchor**, which is what the
//! central-pinned-table family cannot do over a population spanning thirty-odd
//! files in four crates without a pin that an ordinary refactor reds and a re-pin
//! repairs.
//!
//! # The three keys, as rules rather than lists
//!
//! * **Reader key** — every source occupancy of the **call spelling** of a reader
//!   name — an identifier immediately followed by `(`, with a leading dot
//!   required by only SOME of the needles — in the **code half** of a line,
//!   across four walked roots. Keyed on the accessor's *names* rather than the
//!   bare field token because the bare token's occupancy of these roots is
//!   dominated by receivers this run does not touch — **stated as a rule and
//!   deliberately without a ratio, because separating the governed occurrences
//!   from the rest needs the receiver's TYPE, which no instrument in this file
//!   can see.** A ratio written here would be a figure no later base could
//!   regenerate and no reader could check, which is this module's
//!   reformulation-not-refresh rule applied to its own header. Keyed on the
//!   **call** spelling rather than the bare name because the bare name already
//!   occurs in a test function name and in a doc comment.
//! * **Defining-module field key** — every field-token access on a `StackEntry`
//!   receiver inside the type's declaring file. This key exists because privacy
//!   never binds the defining module and the reader key, being keyed on the
//!   accessor's names, is blind by construction to a read that does not call one.
//! * **Writer key** — every occurrence of the write authority's name, **plus**
//!   every receiver-qualified raw assignment to the field on a `StackEntry`
//!   receiver, across the same four roots.
//!
//! Test roots are **out** on the reader and writer keys and **in** for inline
//! `#[cfg(test)]` modules inside walked `src/` files — a decision, not an
//! omission. The defining-module key is **in**, because that file's inline test
//! modules are part of the same file and privacy never binds them.
//!
//! # RESIDUAL, STATED RATHER THAN IMPLIED
//!
//! * **Derive-mediated reads.** `StackEntry` derives `Debug, Clone, PartialEq,
//!   Eq, Serialize, Deserialize` — no `Hash`, no `Copy`, no `Default`.
//!   `Serialize`/`Deserialize` imply generated reads inside the defining module
//!   naming no accessor, so no key reaches them. Direction: **fail-open for a NEW
//!   one.** The serde half is attributed to phase 3's claim 1; the whole-entry
//!   JSON fold in `phase-ai`'s `search_position_hash` to that claim and to phase
//!   1's cache-key claim. A newly added derive is outside every key and must be
//!   attributed by the phase that adds it.
//! * **Receiver-spelling recall of the writer key's raw-assignment conjunct.**
//!   That conjunct is a finite receiver-name whitelist plus an index/chain rule,
//!   so a future `se.controller = p;` or `victim.controller = p;` on a
//!   `StackEntry` receiver in a walked root would **not** red this census. Its
//!   *precision* is measured and is **one false positive, named and adjudicated**
//!   in `WRITER_KEY_TYPED_EXEMPT` — a correction of this run's inherited
//!   "zero false positives, every member typed in situ", which no longer holds at
//!   this base; its *recall* is not measured, and the charter's obligation is
//!   about recall.
//!   Direction: **fail-open.** Closed by **phase 2's privatization**, after which
//!   a raw assignment from outside the declaring module cannot compile — recall
//!   by construction rather than by pattern. Inside phase 1 the partial
//!   instrument is the compiler: after routing, a surviving raw write on a
//!   renamed field is `E0609`.
//! * **Receiver-spelling recall of the DEFINING-MODULE key — the same gap as the
//!   bullet above, and it is declared here because WHAT CLOSES IT IS
//!   DIFFERENT.** `defining_module_occurrences` keys *reads* inside the declaring
//!   file on the same finite receiver whitelist (`entry` / `top` /
//!   `stack_entry` / `self`), so a future `let e: &StackEntry = …;` followed by
//!   `e.controller` in that file is a defining-module read this key cannot see.
//!   Its *precision* is measured and is currently perfect; its *recall* is not
//!   measured, and the charter's obligation is about recall. MEASURED at this
//!   base over the declaring file's code halves, and **STATED AS THE RULE THE
//!   PRECISION CLAIM NEEDS RATHER THAN AS A ROSTER** — on both sides of the
//!   equation, for one reason. The `.controller` field-token hits there divide
//!   into the `self` hits and the rest, and of the rest **NO member is a
//!   `StackEntry` receiver and none carries a whitelisted receiver name**, so
//!   the key admits exactly the `self` hits; and **THOSE ARE EXACTLY THE
//!   `EXEMPT_DEFINING_MODULE` BODIES, ONE PER ROSTER MEMBER** — that constant
//!   is the roster, so the two sides of the equation are read from one place
//!   and neither a total, a per-receiver multiplicity, nor a receiver list is
//!   written here for either side. That is why admitting `self` costs zero
//!   precision.
//!
//!   The non-`self` side's RULE half is not left to this prose: the arm labelled
//!   `M1 x DEFINING-MODULE KEY` plants `victim_object.controller = …` and
//!   reds if a non-`StackEntry` receiver ever joins this key, so no second
//!   instrument is added here beside one that already works. Its POPULATION
//!   half — that the declaring file holds no `StackEntry`-typed non-`self`
//!   receiver — needs the receiver's TYPE, which no instrument in this file can
//!   see, so it stays a measurement and not an assertion. That asymmetry is
//!   exactly why this bullet is a fail-open RESIDUAL rather than a guarantee.
//!
//!   **The reformulation-not-refresh rule has now been borne out on BOTH sides
//!   of this paragraph, which is why neither side is a figure any more.** The
//!   `self` side moved by one when phase 1 added a reader to the family, and by
//!   one again in phase 3-i when the term-3 representation bridge was deleted
//!   and left the roster. The non-`self` side then went the same way inside
//!   that same phase: an earlier draft of this bullet transcribed the receiver
//!   roster with its multiplicities and concluded that every non-`self`
//!   receiver was a different type, and phase 3-i's own fence round-trip test
//!   falsified both halves in one edit — it bound further receivers sharing a
//!   type with one already rostered, which staled the roster and refuted the
//!   universal together. The type universal had in fact never held: rostered
//!   receiver spellings denoting `GameObject` were already present at phase
//!   3-i's base, so that half was false before any phase-3-i edit and the
//!   roster merely concealed it. The identity and the rule above are what the
//!   precision claim actually rests on, and no one of these events moves
//!   either.
//!
//!   **THE WHITELIST'S RECALL IS NOW A NUMBER RATHER THAN AN ESTIMATE, measured
//!   against a population whose membership is independently known.** Run the
//!   same receiver rule over the three coordinates `BUCKET_A_DECLARED` held
//!   before phase 1 routed them — governed-field reads established by
//!   adjudication, not by this rule — and it finds **1 of the 3**. It matched
//!   `entry.controller.hash(` and missed BOTH `Some(announcement.controller)`
//!   sites, because `announcement` is not a whitelisted receiver name. So the
//!   recall gap is not hypothetical and not small: on the one population where
//!   the answer is known independently, this rule sees a third of it.
//!   **The measurement is anchored to the BASE and not to the current register,
//!   and it does not expire with it:** phase 1 has since ROUTED all three
//!   (they are `BUCKET_A_ROUTED` members now, see that constant), so the
//!   register is empty here — but a recall figure is a property of the RULE
//!   measured against a known population, not of the list that happened to name
//!   that population, and nothing about routing the three makes the rule see
//!   `announcement` any better. (That measurement is over bucket (a)'s roots
//!   rather than the declaring file, so it bounds the SHARED receiver rule,
//!   which is what both this bullet and the writer-key bullet above rest on —
//!   the declaring file's own recall remains unmeasured.)
//!
//!   Direction: **fail-open** for a missed read whose value stays
//!   `Option`-shaped. For every other missed read it is closed by the field's
//!   widening to `Option<PlayerId>`, which landed in phase 3-ii-a, and NOT by
//!   phase 2's privatization: privacy never binds the declaring module, so the
//!   instrument there is `E0308`, which a missed read used where a `PlayerId` is
//!   required now raises. That
//!   divergence from the writer-key bullet's closure is the whole reason this is
//!   a separate residual rather than a clause of it.
//! * **THE EXHAUSTIVENESS OF AN `alias` TAG'S `uses: N`.**
//!   `every_alias_tag_enumerates_and_disposes_of_its_uses` PARSES `N` and reds an
//!   OVER-declaration — `N` greater than the dispositions visible inside the
//!   alias's enclosing `fn` body — because that is the direction that slides the
//!   orphan arm's licence window. It cannot red an UNDER-declaration: deciding
//!   whether `N` covers every line that uses the binding needs name-resolution
//!   information a source census does not have, so an alias declaring `uses: 1`
//!   over a binding with three uses passes limb (i). Of such omitted uses, any
//!   that are reader-key members red elsewhere as unclassified; a use that
//!   **writes a non-governed seat** is a member of no key, and its omission from
//!   the enumeration is invisible. Direction: **fail-open.** It is a
//!   PRESENCE-shaped residual, the same class as the `5-K` prose bullet below,
//!   and like that one it is declared rather than repaired. Partially closed by
//!   **widening the binding's type**, which makes its use set compiler-enumerable
//!   (`E0308` at each use) rather than prose-asserted — which is how the one
//!   alias tag that claims a measured singleton says it measured it. The field's
//!   own widening, which landed in phase 3-ii-a, does not do this: an alias tag
//!   binds the result of `by_default_controller()` or of another
//!   `Option`-returning authority, which was already an `Option` before it.
//! * **THE TERM-6 DECLARATION-POSITION CONVENTION, stated here because the
//!   predicate REDS ON THE NATURAL ENGLISH WORD ORDER.** A term-6 tag declares
//!   its disposition in DECLARATION POSITION, at full identifier width — and
//!   **the closed four do not share one anchor, because `delegated` is not a
//!   fourth shape.** The two anchors, which is the whole convention:
//!   - the three SHAPES (`terminal`, `keyed`, `local`) declare themselves
//!     immediately after `shape `, backticked or bare — i.e. "closure shape
//!     `local`", "closure shape `keyed(stack_object_controller)`";
//!   - the **`delegated` PRECONDITION** declares itself immediately after
//!     `CLOSURE: `, naming its one inner authority in parens — i.e. "CLOSURE:
//!     `delegated(stack_object_controller)`". It is deliberately NOT spelled
//!     after `shape `, and a `delegated` claim in `shape ` position is
//!     **REFUSED**: putting it there would make it a fourth shape, which is the
//!     one structural distinction `SHAPES`'s absence of `delegated` exists to
//!     hold. The refusal is mechanical, not a comment — see leg (vii).
//!
//!   The ordering a person reaches for first — "the same `local` closure shape"
//!   — is **NOT accepted**, and one real tag (`game/layers.rs`'s second
//!   `stack_bases` read) was re-spelled when this limb was tightened to
//!   declaration position. Direction: **fail-CLOSED**, deliberately, and not to
//!   be loosened. Why a convention rather than a looser predicate: admitting a
//!   second word order would mean TWO notions of "what shape does this tag
//!   declare" for one closed set — and the looser notion is the one a bare
//!   substring test grows back out of. The whole cost is two anchors a tag
//!   author has to know, which is why they are written down here instead of
//!   being re-derived from a confusing red.
//!
//!   **THE ANCHORS ARE APPLIED ACROSS THE JOINER'S OWN `// ` MARKER, and that
//!   is a NORMALISATION rather than a loosening.** `tags_in_source` joins a
//!   whole-line comment run with `comment_half(l).trim()`, so every interior
//!   line boundary deposits a literal `// ` INSIDE the tag text: a declaration
//!   that wrapped between `shape ` and its word reads `shape // \`keyed(x)\``.
//!   MEASURED at this base: of the seven real term-6 tags, **two of the three
//!   `keyed` tags** (`game/derived_views.rs`, `game/stack.rs`) wrap exactly
//!   there, so an anchor applied without skipping the marker would false-red
//!   them — and the three `local` tags satisfy the un-normalised rule only
//!   because their runs happen to wrap BEFORE `shape` instead. A convention
//!   whose verdict depends on where a comment wrapped is one no author can see
//!   and `rustfmt` does not control, which is why the marker is skipped.
//! * **The `delegated` subject-class check is a PRESENCE check.**
//!   `every_term_6_closure_shape_is_one_of_the_closed_four` reds a `delegated`
//!   tag whose text omits the phrase "indexed to", which is all a text census
//!   can do: it cannot check that a subject CLASS is actually NAMED, so a
//!   `delegated` tag that says "indexed to the usual thing" passes. Same
//!   presence-check class as the `5-K` prose bullet below, and previously
//!   undeclared. Direction: **fail-open.** The one real `delegated` tag
//!   (`game/ability_utils.rs`) names its subject class at length and states where
//!   that class leaves the governed field's; a second one is phase 3's or
//!   parent-charter 3c's to warrant.
//! * **The writer key's four-root boundary, measured rather than assumed.**
//!   **Eleven** crates declare an `engine` dependency, and the writer key walks
//!   `engine` plus three of them, so a raw assignment in one of the other eight
//!   is outside every key here. That boundary was not left as an assumption: the
//!   same receiver-whitelist-plus-index rule was run over the `src` of **all
//!   thirteen** non-walked workspace crates — a superset of those eight, so
//!   non-dependents are swept too rather than argued away — and found **exactly
//!   one** member — a raw assignment to the governed field inside
//!   `engine-wasm`'s `#[cfg(test)] mod restored_card_db_requirements_tests`, a
//!   legacy-state fixture builder. It was a real bypass of the write authority
//!   and was NOT exempted, because exempting a genuine bypass would be a
//!   suppression. Direction: **fail-open**, for one named site — which phase 1
//!   has since ROUTED through the write authority (see the ROUTED IN PHASE 1
//!   paragraph below), so this residual is the SWEEP's record and has no live
//!   member at this candidate. **ANCHORED BY MODULE AND NOT BY COORDINATE**: an
//!   earlier draft named a `file.rs:NNN` address and quoted the assignment line,
//!   and phase 1's own routing round falsified both halves while leaving the
//!   module name true. Regenerate the member list with the module name, e.g.
//!   `git grep -nE '\.controller\b' -- crates/engine-wasm/src`.
//!
//!   **REACH OF THIS MEASUREMENT, DECLARED, because the bullet rested on it and
//!   named no limit.** The receiver-whitelist-plus-index sweep above covered the
//!   **`src`** of the thirteen non-walked crates and **NOT their test trees**, so
//!   a raw assignment in a non-walked crate's `tests/` is outside it — and
//!   `crates/phase-ai/tests/` and `crates/state-codec/tests/`, two roots charter
//!   revision 1 admits, are exactly two such trees. Direction: **fail-open.**
//!   Closed by **phase 2's `E0616` green tree over DIRECT FIELD ACCESSES**, which
//!   binds in a test target of any crate, that target linking the lib as an
//!   extern crate. (This is a reach limit of the SWEEP, not a defect in the
//!   boundary claim: no raw assignment was found in any non-walked crate's
//!   `tests/`, and phase 1's rename pass over every locally buildable member
//!   found none there either.)
//!
//!   **ROUTED IN PHASE 1** (charter revision 1, superseding the frozen scope
//!   rule's "constructions only" statement for this crate, which was false of it
//!   by omission of the write). An earlier draft of these sentences handed the
//!   coordinate to **phase 2** as work it must route. That attribution is
//!   falsified: routing a raw assignment requires naming `replace_controller()`,
//!   phase 1's net-new write authority, and phase 2 is barred from accessor
//!   semantics and narrowing vocabulary — so no phase but phase 1 could do it.
//!   Phase 2's privatization remains the **COMPLETENESS PROOF** — once the field
//!   is private an out-of-crate assignment cannot compile *even from a
//!   `cfg(test)` module* — and a surviving red there is a **PHASE-1 ESCAPE,
//!   reported and not rewritten.**
//! * **THE READER KEY'S BLINDNESS TO A RAW FIELD READ IN AN INLINE
//!   `#[cfg(test)]` MODULE.** This module declares such modules **IN** the
//!   population (above), while the reader key is keyed on the accessor's **call
//!   spellings** — each an identifier immediately followed by `(`, with a leading
//!   dot required by only SOME of the needles — so a bare `entry.controller` read
//!   in one of them names no accessor and is **invisible to the key**. The
//!   direct-field-access residual below **now DOES reach these, and that is the
//!   point of re-keying it to the MECHANISM.** An earlier draft of this sentence
//!   said it did not, because that bullet then scoped itself to the string
//!   `crates/engine/tests/`; re-keyed, its mechanism is any direct field access
//!   from outside the declaring module and its descendants, which these inline
//!   modules are. The two bullets therefore AGREE rather than overlap by
//!   accident: both attribute them to **phase 2's privatization under `E0616`**.
//!   The one part the mechanism excludes is the declaring module and its
//!   descendants — the declaring file's OWN inline test modules — which privacy
//!   never binds and which are phase 3's under `E0308`, exactly as the
//!   three-limb split below says. So
//!   `every_population_member_carries_a_classification` passing over these
//!   modules is **correct behaviour of a key that cannot see them — not evidence
//!   that they are absent**, and that tension was previously undeclared.
//!   **Cause: NEEDLE SHAPE, not reach** — the key does walk these files.
//!   Direction: **fail-OPEN.** What is RECORDED of this blind spot is the UNION
//!   of `BUCKET_A_DECLARED` (un-routable survivors — empty, phase 1
//!   having routed all three) and `BUCKET_A_ROUTED`'s
//!   pinned spellings, and **that union is phase 1's ROUTING-PASS BOOKKEEPING
//!   RESIDUE: the sites the pass happened to encounter and decide about. IT IS
//!   NOT A CARDINALITY OF THIS BLIND SPOT, and no cardinality of this blind spot
//!   may be inferred from it** — nor from how the union happens to SPLIT between
//!   the two lists, which moves whenever a site routes. The class is strictly
//!   larger — measured at phase 1's base, with its
//!   bounds and their instruments, in
//!   `bucket_a_is_empty_of_undeclared_members`'s rustdoc — and sizing it needs
//!   the receiver's TYPE, which no key here can see. A phase 2 or phase 3 planner
//!   inheriting this residual by name must size its own work from that
//!   measurement, never from that union's size. **It is not a new gap class:** it is the
//!   *same* blindness the **defining-module
//!   field key** was invented to cover (see that key's note above, which says so
//!   in its own words), and that key closes it for **exactly one FILE** — not,
//!   as an earlier draft of this sentence had it, for one of the four walked
//!   roots. Stated as a rule rather than a count: *the reader key's
//!   blindness to non-accessor reads is covered by a second key in exactly one
//!   FILE — the declaring file, `defining_module_file()`, not a whole root — and
//!   is uncovered everywhere else.* Attribution, **split by what actually closes
//!   it — THREE limbs, and this list is an INDEX of them: the RULE that produces
//!   the split, and its `rustc` measurement, live in the sub-clause immediately
//!   below and are deliberately not restated here. The limbs do not partition by
//!   ROOT, and `engine/src` appearing in two of them is the whole point:**
//!   - `phase-ai/src`, `manabrew-compat/src` and `phase-llm/src` → **phase 2's
//!     privatization**, which closes it *by construction*, a private field being
//!     unreadable from another crate even from a `cfg(test)` module (the
//!     separate-crate case of the writer-key residual below, so it joins an
//!     existing class);
//!   - the inline `#[cfg(test)]` modules of **every `engine/src` file OTHER THAN
//!     the declaring one** → **phase 2's privatization** as well, under `E0616`,
//!     exactly like the three roots above and **NOT phase 3** — being in the same
//!     crate licenses nothing here;
//!   - **the declaring file's OWN inline test modules** → **phase 3's widening**,
//!     called out separately because **privatization does NOT close those** and
//!     what reds a bare `PlayerId`-shaped read there is `E0308`.
//!
//!   **THE DISCRIMINATOR IS SAME-MODULE-OR-DESCENDANT, NOT SAME-CRATE, and the
//!   difference is the whole of this clause rather than a nicety.** An earlier
//!   draft attributed *all* of `engine/src`'s inline test modules to phase 3
//!   "— same crate, so privacy does not bind". That reason is FALSE, and a right
//!   conclusion resting on it is what got the wrong rule generalised to a test
//!   *target* in the residual below. Rust field privacy is **module**-scoped:
//!   `StackEntry`'s field is declared in `crate::types::game_state`, so it stays
//!   accessible throughout **that module and its descendants** — which is why
//!   the declaring file's own inline `#[cfg(test)]` modules genuinely survive
//!   privatization — and is inaccessible via **`E0616`** from every module that
//!   is *not* a descendant, **including inline `#[cfg(test)]` modules in other
//!   `engine/src` files, which are in the same crate and get no licence from
//!   that.** So the `engine/src` half SPLITS by module rather than resolving by
//!   root: the declaring file's own inline test modules are phase 3's under
//!   `E0308`, and every other `engine/src` inline test module reds at **phase
//!   2's privatization** under `E0616`, exactly like the other three roots.
//!   MEASURED directly with `rustc 1.98.1` on a four-module replica of this
//!   layout: a read of a private field from a same-crate NON-descendant module
//!   is `E0616`, identically to an assignment beside it; a read from a
//!   descendant module — including the declaring module's own `#[cfg(test)]`
//!   child — compiles clean. The charter's A2 states this bound correctly
//!   ("for reads outside the defining module only"), and where this module
//!   disagreed with it the charter was right.
//!
//!   A fourth, field-token read key over the other three roots was
//!   considered and refused: the bare field token's occupancy of those roots is
//!   dominated by receivers this run does not touch, so such a key would hand
//!   back every one of them to adjudicate away *by type* — which it cannot see —
//!   to find these few, making its own false-positive list larger than the
//!   population it finds. **No ratio and no magnitude is written here**, for the
//!   reason the reader key's own note gives: the governed subset is not separable
//!   by any instrument in this file, so neither figure is regenerable.
//! * **A DIRECT FIELD ACCESS ON A `StackEntry` RECEIVER FROM OUTSIDE
//!   `crate::types::game_state` AND ITS DESCENDANTS — read or raw write, in ANY
//!   root. Keyed to the MECHANISM, and the three superseded drafts are kept here
//!   because this bullet has now been wrong three times, each time in a way the
//!   next root would have re-armed.** Draft one attributed BOTH halves to
//!   phase 3. Draft two corrected the writes to phase 2 and left the reads at
//!   phase 3, calling itself a SPLIT attribution — and the sentence it wrote for
//!   its writes ("a test target links the library as an extern crate") is
//!   precisely the reason the READS move too; it diagnosed the defect in one half
//!   and did not apply it to the other. There is no split: ONE mechanism closes
//!   both. Draft three got the attribution right for ONE DIRECTORY and keyed the
//!   class to that directory string, `crates/engine/tests/` — which under-states
//!   the class (`crates/phase-ai/tests/` and `crates/state-codec/tests/` carry it
//!   too) and, being path-keyed, re-arms the identical defect at the next root.
//!   **That is why this bullet is now keyed to the mechanism above rather than to
//!   any path, and why it says nothing about which roots a frozen scope admits:**
//!   root admission is a scope question that a charter revision moves, and a
//!   residual that restates it goes stale with it. Direction: **fail-open here**,
//!   attributed as follows:
//!   - **ROUTED IN PHASE 1** (charter revision 1, superseding the frozen scope
//!     rule's out-of-engine reader bullet and its census parenthetical). Phase 1
//!     routes every such read through the reader set and every such raw
//!     assignment through `replace_controller()`, in every root its scope rule
//!     admits by role. **The COMPLETENESS PROOF is phase 2's `E0616` GREEN TREE
//!     OVER DIRECT FIELD ACCESSES**, and a surviving red there is classified by
//!     §3.1 of that revision: an **`E0451`** construction is phase 2's own
//!     chartered work; a **DECLARED INSTRUMENT** (the register is
//!     `BUCKET_A_DECLARED` in this module, and phase 2 READS it rather than
//!     adjudicating membership or assuming a cardinality) is NOT an escape; a red
//!     in a root **NO phase's scope rule admits** is a NEWLY DISCOVERED ROOT,
//!     reported with the root named, not attributed to phase 1, and routable only
//!     after a revision grows a scope path; anything else is a **PHASE-1 ESCAPE,
//!     reported and NOT rewritten there** — phase 2 is barred from accessor
//!     semantics and narrowing vocabulary, which is exactly what a rewrite needs.
//!     **DERIVE-MEDIATED READS ARE OUTSIDE THIS PROOF** — the six derives on
//!     `StackEntry` expand inside the declaring module, where privacy never
//!     binds, so privatization reds none of them — and they are the charter's
//!     claim 6(e)'s.
//!   - **NOT phase 3, and under ONE instrument: `E0616`.** A test target links
//!     the library as an extern crate, so a private field is neither readable nor
//!     assignable there — exactly as from `engine-wasm` — which is the same
//!     reasoning the writer-key residual above spells out for a `cfg(test)`
//!     module. MEASURED with `rustc 1.98.1`: a private field reds `E0616` on a
//!     field ACCESS whether that access reads or assigns, both from a `--test`
//!     target linking the lib as an extern crate and from a same-crate
//!     non-descendant module. (A field named in a struct LITERAL is the separate
//!     `E0451`, also measured; that is the construction class, which the bullet
//!     below attributes.)
//!   - **the bound is MODULE scope, not crate scope**, and stating it that way
//!     is what keeps this bullet from regrowing its own defect: `StackEntry`'s
//!     field is declared in `crate::types::game_state`, so privatization reds
//!     every read outside **that module and its descendants**, and an
//!     integration-test target is not merely a different module but a separate
//!     crate. See the reader-key blindness residual above for the full rule and
//!     its measurement.
//!   - **the only reads phase 3's widening owns are the ones privatization
//!     CANNOT red** — those inside `crate::types::game_state` and its
//!     descendants, where the field stays accessible and the sole instrument is
//!     therefore `E0308` on the widened type. That set is DISJOINT from this
//!     bullet's mechanism by construction — the mechanism says "from OUTSIDE
//!     that module and its descendants" — which is why no part of this class is
//!     phase 3's, in any root, and why the statement needs no root named to be
//!     true of the next one.
//!
//!   **WHY THIS MATTERS TO A PHASE-2 PLANNER, which is the reason it is a
//!   correctness repair and not a wording one.** Phase 2 is chartered as a
//!   near-zero-judgement mechanical pass over CONSTRUCTION sites. Reads
//!   anywhere in this class red at it too, so a planner told by this bullet that
//!   reads are phase 3's under a different instrument discovers them as an
//!   unbudgeted compile wall instead of as scoped work. **Phase 1's routing does
//!   not remove that wall — it is what makes the wall GREEN**, and the
//!   `DEFERRED(phase 2)` row in phase 1's matrix is where the dependency is
//!   recorded.
//!
//!   **THE CLASS IS "MEMBERS OF NO KEY", NOT "MEMBERS":** "members" is this
//!   module's word for *key* members, and the reads and raw writes at issue are
//!   members of no key — a non-`src` test root is outside all four walked roots
//!   and a `cfg(test)` module's bare field read names no needle, so no key here
//!   reaches either (see the construction-class bullet below). **No
//!   cardinality is asserted here**, deliberately, and the attribution above is
//!   wrong-or-right independently of the magnitude: three instruments were tried
//!   on this subset and returned three different answers, because the governed
//!   receivers are not separable from the rest by any text rule in this file. See
//!   that bullet for why a count in this area has no business being written down.
//! * **CONSTRUCTION OF THE GOVERNED FIELD IS OUTSIDE EVERY KEY, IN EVERY ROOT,
//!   IN BOTH SPELLINGS — meaning the field-init POSITION, which is not the same
//!   claim as "no key member sits on a construction LINE". Cause: NEEDLE SHAPE,
//!   not reach — the keys do walk these files.** **NEITHER a paren NOR a dot is
//!   universal across the three keys, and a cause keyed on either one alone is
//!   the wrong cause for a right verdict.** The READER key's needles are CALL
//!   spellings — an identifier immediately followed by `(` — and only SOME of
//!   them carry a leading **dot**: among `READER_NEEDLES`, the spellings
//!   `stack_object_controller(`, `announcement_window_controller(` and
//!   `targeting_source_controller(` carry no leading dot at all. The first two
//!   name FREE FUNCTIONS, which have no receiver to hang a dot on. The third
//!   names a **METHOD** whose dot is dropped ON PURPOSE, so that the key matches
//!   that name through any receiver — which is exactly why
//!   `READER_KEY_SELF_REFERENCE_EXEMPT` has to ADJUDICATE the overlay's
//!   same-named call rather than never seeing it. `WRITER_NEEDLE` is
//!   `.replace_controller(`, and both occurrence scanners
//!   (`raw_write_occurrences`, `defining_module_occurrences`) search
//!   `.controller` — **a dot and no paren**, which is the other half of why
//!   neither predicate is universal, and why `call_occurrences` needs a rustdoc
//!   at all. The verdict rests on the invariant that covers BOTH needle shapes,
//!   which is the only form of it that holds: a field-init position holds neither a
//!   call spelling nor a dot, so a `StackEntry { … }` literal that sets the
//!   by-default controller is invisible to every key — and **BOTH SPELLINGS MUST
//!   BE NAMED, because the second one defeats the obvious needle**:
//!   - the **colon** form, `controller: p`;
//!   - the **field-init SHORTHAND** form — a bare `controller`, with **no colon
//!     at all** (`StackEntry { id, source_id: source, controller, kind: … }`, as
//!     `phase-ai/src/test_support.rs` writes it).
//!
//!   A needle keyed on `controller:` would miss every shorthand site, so a
//!   declaration naming only that spelling would install a fresh blind spot in
//!   the act of declaring the old one. No pattern anywhere in this module is
//!   keyed on either form. This is the same needle-shape class as the
//!   reader-key-blindness bullet above, one level up, and it is
//!   **root-INDEPENDENT**: sites in both spellings occur inside the four WALKED
//!   roots as well as outside them, so walking more files cannot close it.
//!   Direction: **fail-OPEN.**
//!
//!   **THE LINE-GRANULARITY NARROWING, because the universal above was written
//!   without it.** A dotless needle CAN share a line with a construction. The
//!   witness, named BY ENCLOSING SYMBOL AND BY THE PROPERTY THAT MAKES IT ONE
//!   rather than by a line coordinate and a transcribed fragment: the
//!   `controller` field-init of `stack_entry_detail` in
//!   `engine/src/game/derived_views.rs`, where a dotless reader needle shares
//!   its line with a field-init that constructs a `StackEntryDisplay` rather
//!   than a `StackEntry` — so the governed-field claim is unharmed, but read at
//!   line granularity "outside every key, in every root" is false, and that is
//!   how it was phrased.
//!
//!   **RELOCATED, NOT CLOSED, in phase 3-i, and stated so rather than consumed
//!   in silence.** That phase collapsed the cited site's `match` into a single
//!   field-init, which falsified BOTH halves of the old wording — the line
//!   coordinate and the quoted fragment — and nothing in this module arms a
//!   module-doc prose coordinate, so it would have gone stale silently. A
//!   falsified transcription is repaired by restating it as a CONCEPT, never by
//!   substituting the new spelling, because substitution resets the clock. The
//!   example's substance survives the collapse untouched: the collapsed line is
//!   STILL a dotless reader needle sharing a line with a field-init, so this is
//!   still the narrowing's witness.
//!
//!   **ATTRIBUTION: THE WHOLE CLASS IS PHASE 2's, declaring-file literals
//!   INCLUDED** — the charter's deferral list says so in as many words ("Every
//!   construction-site rewrite, **including the literals inside the type's
//!   declaring file that privacy never binds** → phase 2"), and phase 3's
//!   deferral list contains no constructions at all. Do **not** split this class
//!   across phases by asking what reds it: *what reds it* and *which phase owns
//!   the rewrite* are different questions, and only the second decides
//!   attribution. The mechanism distinction belongs INSIDE phase 2's half:
//!   - **THE DISCRIMINATOR IS SAME-MODULE-OR-DESCENDANT, NOT SAME-CRATE, ON THE
//!     CONSTRUCTION SIDE TOO:** a struct literal naming the governed field from
//!     OUTSIDE `crate::types::game_state` and its descendants is **`E0451`** —
//!     in every other package, in this package's `tests/`, `benches/`,
//!     `examples/`, `src/bin/` and `build.rs`, each of which links the lib as an
//!     extern crate, **and equally on this crate's own lib target, in every
//!     `engine/src` module that is not a descendant of the declaring one.**
//!     Measured at phase 2 by privatizing the field and compiling this package's
//!     own lib target alone: construction sites under `engine/src/game/` red
//!     `E0451` there, with no `E0616` beside them.
//!     **THE SUPERSEDED DRAFT IS KEPT RATHER THAN ERASED, because this is the
//!     FOURTH recurrence of the same-crate reason in this file and the record is
//!     the point:** it read *"privacy reds only the separate-crate sites — any
//!     compilation unit other than the declaring crate's own lib target"*, which
//!     is the construction-side twin of the read-side draft the clause above
//!     already calls false, and it was wrong in the same way for the same
//!     reason. **No cardinality is written here**, for the reason the paragraph
//!     below gives.
//!   - **inside the declaring module and its descendants privacy never binds, so
//!     the compiler-blind half is the DECLARING MODULE'S OWN TREE** — not the
//!     declaring crate — and for that half **phase 2 cannot rely on the compiler
//!     alone.** The charter already anticipates this: claim 7(ii) proposes
//!     extending claim 6(a)'s defining-module key from
//!     field *accesses* to field-name occupancies in a **construction position**
//!     in that file, noting that the key as chartered "is read-shaped and does
//!     not reach a literal"; claim 7(i)'s alternative re-runs the field rename,
//!     where a literal naming the field fails **`E0560`** — and only on targets
//!     that are actually built, so a lib-only pass reports an empty population
//!     and is wrong. **PHASE 2 SELECTED ROUTE (i), MEASURED IT UNOBTAINABLE FOR
//!     THIS HALF, AND ENUMERATED WITH THE PLAN'S WARN-ONLY NAME-KEYED PROBE — a
//!     `#[deprecated]` marker on the governed field, which is NEITHER of claim
//!     7's two named routes and reports at WARNING level rather than at error
//!     level.** The mechanism is the limit that sharpens that last clause for
//!     every phase which reuses the instrument: this package carries a **self
//!     dev-dependency**, so its own lib-test unit CONSUMES the lib's metadata
//!     and is skipped whenever the lib fails — which an error-producing probe on
//!     this field makes it do. Such a probe therefore reports nothing at all
//!     from the inline `cfg(test)` modules, while the warn-only key keeps the
//!     lib green, so the lib-test unit IS scheduled, compiles and reports —
//!     which is what makes the resulting absence a MEASURED absence rather than
//!     skipped-unit silence. Confirmed against an isolated replica built with
//!     and without that `[dev-dependencies]` line, so route (i) is unobtainable
//!     at error level **for every unit the lib's failure skips — the declaring
//!     file's inline `cfg(test)` children, which is where this class sits — on
//!     any invocation**, not merely on a lib-only pass; the subject is those
//!     units rather than the declaring module's whole tree, whose non-test
//!     descendants compile in the lib and would red there at lib-compile time.
//!     **THE SUPERSEDED SENTENCE IS KEPT RATHER THAN ERASED, as everywhere else
//!     in this bullet:** it read *"Phase 2 took route (i), and measured one
//!     limit that sharpens that last clause"*, which is true of the SELECTION
//!     and is then followed by a proof that route (i)'s own probe is silent here
//!     — leaving route (i) named as the instrument of record for this class with
//!     no instrument stated to have fired. A phase-3 or phase-4 planner reads
//!     this header, not a commit message, so the instrument that actually fired
//!     has to be named here. **BOTH INSTRUMENTS ESTABLISH THE SAME PROPOSITION
//!     — *this site names the field* — because route (i) is a RENAME, and
//!     `E0560` is "struct has no field named X". What the warn-only probe gives
//!     up is SEVERITY and DISCRIMINATION, not the proposition:** route (i)
//!     reports at ERROR level where the marker reports at WARNING level, so a
//!     leg labelled with an error code is not satisfied by this probe's output,
//!     and a warning population is suppressible IN PRINCIPLE at the site
//!     (`#[allow(deprecated)]`) and cappable by lint configuration where an
//!     error population is neither — measured NOT suppressed here, as this crate
//!     carries no such ATTRIBUTE on any code line, the string occurring nowhere
//!     in the crate but in this sentence's own prose, which is why the key is
//!     attribute-anchored and not a bare string search, and its manifest
//!     carries no `[lints]` table;
//!     and route (i) tells a CONSTRUCTION POSITION from a FIELD ACCESS **by
//!     error code** — `E0560` on a field-init position against the `E0609` this
//!     header already records for a renamed field's surviving access — where
//!     the marker fires on both alike and hands back a single undifferentiated
//!     warning population. **THAT IS THE AFFIRMED SPLIT AND IT STOPS THERE.**
//!     Charter revision 1 rules that "the **construction** half of the same
//!     error list *is* separated by code (`E0560` …)" — but equally that "the
//!     instrument for the reads-versus-writes split is **NOT** an error code,
//!     and round 1 implied one it cannot have", because a raw read and a raw
//!     assignment both red `E0609` and are "one population at the compiler"
//!     (errata E2a). READ VERSUS WRITE is therefore a per-site syntactic
//!     inspection, not an error-code triage: "if the field access is the
//!     **left-hand side of an assignment** … it is limb (ii)", otherwise limb
//!     (i). Do not over-read the clause above into that forbidden form — a
//!     previous round did exactly that, which is why revision 1 says so in
//!     terms. That serves the chartered purpose — enumerating the half no green
//!     tree reaches — but it must not be read back as an error-level result, and
//!     a later phase that needs the construction-versus-access split cannot get
//!     it from this probe.
//!     **RECORDED IN ONE CLAUSE RATHER THAN THE USUAL PARAGRAPH, BECAUSE CLAIM 7
//!     BARS THE PHRASE ITSELF:** an earlier draft of this sentence stated the
//!     loss as a PRIVACY proposition rather than a NAME one, which is a
//!     misstatement in the specific way claim 7 forecloses — privatization "is
//!     not such an instrument and the plan must not present it as one", the
//!     error list being "empty for the declaring file **by construction**",
//!     which is exactly what the first half of this bullet proves.
//!
//!   **NO CARDINALITY IS ASSERTED, and the reason is evidence rather than
//!   caution.** Enumerating this class was attempted **six** times during phase 1
//!   and produced six different figures, and the instrument class fails on **both
//!   available axes, not one**: *reach*, because the first example found sat in a
//!   test root and that sample silently became the search space, so four
//!   successive corrections each found one more population; and *predicate*,
//!   because `StackEntry\s*\{` also matches **return-type position**
//!   (`-> StackEntry {`), which is not a construction at all, and a one-pass
//!   nested-brace flattener collapses a flat literal to `{}` and silently drops
//!   every shorthand hit. **The occurrence count that stood against that
//!   return-type pattern is WITHDRAWN rather than refreshed**, per this module's
//!   reformulation-not-refresh rule — and the demonstration is this very
//!   bullet, which QUOTES that pattern just above, so the predicate counts the
//!   prose that describes it and a pure prose edit here moves the figure with no
//!   construction added or removed. No magnitude is asserted in either
//!   direction, because a bullet whose thesis is that counts in this area are
//!   untrustworthy has no business asserting one. A figure from an instrument
//!   that has failed on both axes — and that counts its own description — is not
//!   a measurement a later phase should plan against; a rule stated
//!   over the mechanism needs no cardinality and cannot go stale the way those
//!   six figures did. **Phase 2 sizes the declaring module's own tree from the
//!   compiler AT WARNING LEVEL, by a name key that is neither of claim 7's two
//!   named routes** — because inside that tree an error-producing probe fails
//!   the lib and so SKIPS this package's own lib-test unit, which reports
//!   nothing, while the warn-only key keeps the lib green and reports; the
//!   claim-7 bullet above carries the mechanism. **THE SUPERSEDED SENTENCE IS
//!   KEPT RATHER THAN ERASED, by the same reformulation-not-refresh rule this
//!   paragraph applies to its own figures:** it read *"Phase 2 sizes this from
//!   the compiler by one of claim 7's two named routes — the only instruments
//!   here with no reach gap"*, and **THIS PHASE'S OWN MEASUREMENT FALSIFIED BOTH
//!   HALVES** — the instrument that fired is neither named route, and 7(i)'s
//!   reach gap is not absent but total **FOR THIS CLASS — the class, not the
//!   package**: under the rename those errors fire on the lib target itself, so
//!   route (i) DOES red production construction sites in this package, and what
//!   it cannot reach is any unit the lib's failure skips, the declaring file's
//!   inline `cfg(test)` children among them. The PROPOSITION is unchanged —
//!   these sites name the field — and what the warn-only probe gives up is
//!   severity and the error-code position split, per the claim-7 bullet above;
//!   no cardinality rides on either instrument.
//!   Whether a literal that does NOT name the field is admissible at all
//!   against a type with a private field is likewise the compiler's to settle,
//!   so even the population's SHAPE is a phase-2 measurement rather than a
//!   phase-1 claim.
//!
//!   **PHASE 1 OWES THE DECLARATION, NOT A KEY.** Adding a construction key here
//!   would be phase 2's claim 7(ii) done in the wrong phase, so this bullet adds
//!   none — the same split the `5-K` prose bullet below takes. What phase 1 owes
//!   is the MECHANISM, and the mechanism is that a raw WRITE of the governed
//!   field joins the separate-crate half as an **access** rather than as a
//!   construction: privatization reds it `E0616` and not `E0451`, which is
//!   errata E2a's measured distinction and is what makes a write phase-2
//!   collateral rather than phase-2 scope.
//!
//!   **AN EARLIER DRAFT OF THIS BULLET NAMED TWO WRITES AS LIVE `E0616` MEMBERS,
//!   PRESENT TENSE, AND PHASE 1 ITSELF FALSIFIED IT.** It cited the raw write in
//!   the engine's `cr733_resolved_stack_push` integration test and the one in
//!   `engine-wasm`'s legacy-state fixture builder (the writer-key bullet above),
//!   each by `file.rs:NNN` address **and** by quoted assignment line. Phase 1's
//!   routing round routed BOTH through `replace_controller()`, so at this
//!   candidate neither is a field access and privatizing the field reds neither —
//!   both are method calls. MEASURED here, as the only claim this bullet makes
//!   about either: `git grep -nE '\.controller\b' --
//!   crates/engine/tests/integration/cr733_resolved_stack_push.rs` returns
//!   nothing, where `\.entry\b` over the same file returns many, and the same
//!   pattern over `crates/engine-wasm/src` reaches only `GameObject` receivers
//!   (they carry `base_controller` too, which `StackEntry` has no field for),
//!   against a `replace_controller` run over the identical scope that returns the
//!   routed write. **NO FIGURE FOR PHASE 2's `E0616` LIMB IS ASSERTED HERE AND
//!   THIS BULLET DOES NOT MEASURE ONE** — sizing that limb is phase 2's, and it
//!   IS sized from the compiler, but by different instruments depending on where
//!   the site sits rather than by a single claim-7 route: error-level privacy
//!   (`E0616`) outside the declaring module **and its descendants**, and inside
//!   the declaring module's own tree — the inline `cfg(test)` children of the
//!   declaring file included, which is where this class sits — the warn-only
//!   name-keyed probe of the claim-7 bullet above, that being the half privacy
//!   cannot red.
//!   **THE SUPERSEDED CROSS-REFERENCE IS KEPT RATHER THAN ERASED, per this
//!   module's reformulation-not-refresh rule:** it read *"by the same claim-7
//!   route this bullet points at for the construction half"*, and what went
//!   stale is the SINGLE-ROUTE cross-reference rather than the from-the-compiler
//!   claim — after this round the bullet above points at the warn-only probe for
//!   the compiler-blind half, at warning level, and at no claim-7 route. Two
//!   named members whose measured membership is now zero is exactly the
//!   mis-sizing a figure here would hand a phase-2 planner.
//! * **The PROSE CONTENT of a `5-K` warrant.** The arms below are **presence**
//!   checks: that a `5-K` tag names a construct at all, and that it carries an
//!   `Admitted kind set: {…}` segment. Whether the construct it names genuinely
//!   excludes the controllerless kind **before** the read on **every** inbound
//!   path is free prose, and no part of this census decides it. Direction:
//!   **fail-open.** Its sharpest consequence, named because it can empty the
//!   instrument rather than merely blunt it: a genuine `5-P` site re-tagged
//!   `5-K` with plausible prose passes here **and** leaves `FIVE_P_ROSTER`
//!   empty — and a zero-cardinality roster is a VALID declared outcome, so
//!   nothing mechanical separates "legitimately zero" from "mis-tagged away".
//!   That is a sanctioned later-phase result; what phase 1 owes is to say so.
//! * **A wrongly classified site.** A site that answers *some* question passes
//!   even if it answers the wrong one. Direction: **fail-open at the census.**
//!   The second instrument is phase 3's per-term behavioural legs, and their
//!   boundary is precise: the legs are **per term, not per site**, so they catch
//!   a misclassification only where a leg exercises the misclassified
//!   expression. That is why the `absence=` field and its derivation sentence
//!   are mandatory — the record is what makes a misclassification visible to a
//!   reader at the site, where no leg reaches.
//!
//! # MEASURED CEILINGS
//!
//! The reader key reaches **four** `src` roots and nothing else; the
//! defining-module key reaches **one** file; the writer key reaches four roots
//! plus that file. **The three instruments are not complementary and their
//! conjunction is not claimed to be total.** What is claimed is exactly their
//! stated reaches, with the remainder named above.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::loop_shortcut_offer_writer_census::rs_files;
use super::source_census::{code, code_span};

// ---------------------------------------------------------------------------
// Rosters — each in the fail-closed shape `source_census.rs`'s own producer
// guard uses: a mechanical population predicate plus an adjudication list whose
// entries each carry a reason that has to survive a reader who disagrees.
// Neither direction is possible to do silently.
// ---------------------------------------------------------------------------

/// THE 5-P ROSTER — every site this phase asserts a controller present on the
/// PHASE ORDER alone (charter term 5, `5-P`), with the reason, the warrant that
/// is NOT available, and the phase that owes the re-adjudication.
///
/// A `5-P`-tagged site not listed here reds as unclassified; a listed entry with
/// no `5-P`-tagged site reds as an orphan. Neither is possible to do silently.
/// **A ZERO-CARDINALITY ROSTER IS A VALID DECLARED OUTCOME** and the mechanism
/// exists before the first site needs it — the charter does not freeze this
/// cardinality, and a roster that grew since phase 1 is a phase-1 escape, not a
/// deferral.
const FIVE_P_ROSTER: &[(&str, &str)] = &[(
    "engine/src/game/stack.rs::resolving_object_controller",
    "No construct excludes the controllerless kind on EVERY inbound path: the one \
     production caller (`players::substitute_chooser_election`) is reached from \
     `effects/change_zone.rs` behind `entry.ability().expect(..)` (5-K on THAT \
     path) and from `effects/choose_from_zone.rs` straight off \
     `state.resolving_stack_entry` (no guard). Widening propagates into a \
     `WaitingFor::ChooseFromZoneOpponentChooser` DECLARATION, which phase 1 \
     defers and no phase in 3a-II claims; totaling is forbidden. REACH: the \
     assertion covers exactly the FALLBACK expression and nothing more. \
     Placement is still (B) — inside the `Some(_) | None` arm, never a common \
     prologue, which term 5's own `5-P` clause forbids — and the `expect` now \
     sits in the `unwrap_or_else` fallback rather than hoisted above the chain, \
     so it no longer also evaluates on the sub-path where \
     `incarnation_controller` answers `Some` and the by-default value is never \
     used (the earlier HOISTED reach, closed in place rather than handed on). It \
     does NOT reach the `obj.zone == Zone::Stack` arm, which reads no by-default \
     controller. PARENT-CHARTER 3c — A LATER RUN, NOT this charter's phase 3 — \
     MUST still re-warrant, widen or refuse this site before it lands; what it \
     inherits is the phase-ordering warrant over the fallback expression, which \
     is an obligation phase 1 cannot discharge because no construct excludes the \
     kind here.",
)];

/// THE CALLER-COMPOSED 5-K ROSTER — every site whose `5-K` warrant is its
/// CALLERS' rather than its own, with the measured caller count this census
/// asserts.
///
/// Caller-side composition is **not stable where callee-side is**: a callee's
/// first statement guards every path by construction and cannot be bypassed,
/// while an enumerated caller set can be **silently invalidated by a third
/// caller** — and no mutation below reds that, because a new caller is not a new
/// population member. So the clause is admissible only together with this guard:
/// the census asserts each symbol's caller count by the same grep that measured
/// it, and a NEW caller reds rather than quietly unwarranting the read.
const FIVE_K_CALLER_COMPOSED: &[(&str, &str, usize, &str)] = &[
    (
        "engine/src/game/stack.rs",
        "pending_spell_resolution_snapshot",
        3,
        "Contains no construct inspecting `entry.kind`. All three callers are inside \
         `resolve_top` and strictly AFTER its dispatching `match &entry.kind`, whose \
         `CombatDamage` arm is `unreachable!`. Union of admitted kind sets: \
         {Spell, ActivatedAbility, TriggeredAbility}.",
    ),
    (
        "engine/src/game/stack.rs",
        "arm_on_resolution_hooks",
        2,
        "Contains no construct inspecting `entry.kind`, and its local \
         `if has_rebound && cast_from_zone == Some(Zone::Hand)` guard is NOT a kind \
         warrant: it forces `ability.is_some()`, but `ability: Option<&ResolvedAbility>` \
         is a parameter DECOUPLED from `entry`, so a caller may pass `Some(ability)` \
         with any `entry`. One caller is inside `resolve_top` after its dispatch; the \
         other is behind a refutable `let StackEntryKind::Spell { .. } = &entry.kind \
         else { unreachable!(..) }`. Union: {Spell, ActivatedAbility, TriggeredAbility}.",
    ),
];

/// Production authorities permitted to push a CONTROLLERLESS stack object.
///
/// **Empty until parent-charter 3c**, which lands the first production push.
/// `StackEntry::combat_damage` landed in phase 3-ii-a, and no production code
/// calls it before 3c. An occupancy of that constructor that is neither a
/// declared push authority here nor a rostered test fixture
/// (`CONTROLLERLESS_FIXTURE_AUTHORITIES`, a test-scoped roster that 3c must not
/// mistake for this one) reds, naming the file and line, and the failure message
/// names the `FIVE_P_ROSTER` and 3c's re-adjudication obligation.
///
/// **Direction, named rather than implied:** fail-CLOSED for the push spelling
/// the charter assigns 3c, apart from the fixture roster's residuals (named in
/// `no_undeclared_controllerless_push_authority`'s rustdoc), and fail-OPEN for a
/// novel push spelling — a push assembled from a struct literal or a raw `kind`
/// write is outside this arm,
/// partially covered by the defining-module and writer keys and otherwise
/// carried by the named residuals above. **The constructor landed in phase 3-ii-a
/// under the spelling `PUSH_AUTHORITY_NEEDLES` already carried**, so the needle
/// needed no change.
const CONTROLLERLESS_PUSH_AUTHORITIES: &[(&str, &str)] = &[];

/// Test-scoped roster of controllerless `StackEntry::combat_damage` occupancies in test
/// fixtures, keyed (file, enclosing fn, declared occupancy count, reason). It is NOT the
/// production roster: parent-charter 3c must not mistake it for
/// `CONTROLLERLESS_PUSH_AUTHORITIES`. A row is honoured only at a line after the file's last
/// `#[cfg(test)]` attribute. The line guard's fail-open residual: a non-test
/// item placed after a file's last `#[cfg(test)]` passes it, so a production occupancy there
/// whose file and `fn` match a row is admitted as a fixture. It and the arm's other residuals
/// are named in `no_undeclared_controllerless_push_authority`'s rustdoc.
const CONTROLLERLESS_FIXTURE_AUTHORITIES: &[(&str, &str, usize, &str)] = &[
    (
        "phase-ai/src/planner/mod.rs",
        "controllerless_entry",
        1,
        "The planner's controllerless fixture, inside its file-end test module: the \
         transposition-key tests need a stack entry with no by-default controller to show \
         that the key's absent arm separates absence from every seat byte, and the \
         constructor is the authority that builds one.",
    ),
    (
        "manabrew-compat/src/lib.rs",
        "build_stack_encodes_a_controllerless_entry_as_the_empty_default",
        1,
        "The manabrew stack encode's controllerless fixture, inside its file-end test module: \
         the test asserts the `controller_id` `build_stack` writes for a stack entry with no \
         by-default controller, and the constructor is the authority that builds one.",
    ),
    (
        "phase-llm/src/game_decision.rs",
        "fingerprint_shows_an_absent_controller_beside_a_present_one",
        1,
        "The LLM decision fingerprint's controllerless fixture, inside its file-end test \
         module: the test asserts the part `stack_entry_fingerprint_part` writes for a stack \
         entry with no by-default controller, and the constructor is the authority that \
         builds one.",
    ),
    (
        "phase-llm/src/render/game.rs",
        "stack_render_labels_a_controllerless_entry",
        1,
        "The LLM board render's controllerless fixture, inside its file-end test module: the \
         test asserts the line `push_stack` writes for a stack entry with no by-default \
         controller, and the constructor is the authority that builds one.",
    ),
    (
        "engine/src/game/engine.rs",
        "controllerless_entry",
        1,
        "The term-1a legs' controllerless fixture, inside the file-end test \
         module: the standing-pass rung and the turn-boundary auto-pass interrupt are \
         asserted for a top with no by-default controller, and the constructor is the \
         authority that builds one.",
    ),
    (
        "engine/src/game/filter.rs",
        "controllerless_entry",
        1,
        "The term-2 leg's controllerless fixture at the stack-entry filter, inside the \
         file-end test module: the `Typed` arm is asserted for a stack entry with no \
         by-default controller, and the constructor is the authority that builds one.",
    ),
    (
        "engine/src/ai_support/evoke.rs",
        "controllerless_entry",
        1,
        "The term-2 leg's controllerless fixture at the opponent stack-object query, inside \
         the file's only test module: the query and the crime authority are asserted for a \
         stack entry with no by-default controller, and the constructor is the authority \
         that builds one.",
    ),
    (
        "engine/src/types/game_state.rs",
        "controllerless_entry",
        1,
        "The write-authority leg's fixture, inside the file-end accessor-family test module: \
         `replace_controller` is driven against an entry of a kind no rule gives a \
         controller, and the constructor is the authority that builds one.",
    ),
];

/// The constructor spellings arm 6 is keyed on. See the note above on why this
/// list, not a construction-position discriminator, is phase 1's instrument.
const PUSH_AUTHORITY_NEEDLES: &[&str] = &["StackEntry::combat_damage("];

/// Writer-key members the receiver-name whitelist reaches but which are NOT
/// `StackEntry` writes — each an ADJUDICATION with its measured reason, not a
/// suppression, and each reason has to survive a reader who disagrees.
///
/// **A MEASURED CORRECTION, recorded rather than laundered.** The run's inherited
/// measurement of this key reported **zero false positives**, every member typed
/// in situ. That is no longer true at this base: the receiver-name whitelist is a
/// text pattern and cannot see types, so a DIFFERENT struct whose field is also
/// `controller` and whose binding is also named `entry` joins the key. The
/// precision claim therefore moves from "zero false positives" to "one, named and
/// adjudicated", while the key's *recall* residual is unchanged and still
/// fail-open (see this module's header).
const WRITER_KEY_TYPED_EXEMPT: &[(&str, usize, &str)] = &[(
    "engine/src/game/replacement.rs",
    8509,
    "NOT a `StackEntry` write. MEASURED in situ: `entry` here is bound by \
     `state.liminal_entries.get_mut(&entrant)`, so it is a `LiminalEntry` — its \
     own `.kind` is a `LiminalEntryKind` and the write's sibling line assigns \
     `projected.controller` on a projected card. The receiver-name whitelist \
     cannot see types, which is exactly why this is an adjudication and not a \
     pattern refinement: narrowing the pattern to exclude it would need type \
     information a source census does not have. \
     SHAPE AT THIS COORDINATE: `entry.controller = controller`",
)];

/// Defining-module field-key survivors — the `EXEMPT` shape, extended: the body's
/// `fn` name, the declared count of field-token occurrences in that body, and a
/// prose reason that has to survive a reader who disagrees. Each is a body of the
/// accessor family or of the write authority, and that IDENTITY is the
/// membership rule; `exempt_defining_module_bodies_hold_their_declared_occurrence_count`
/// asserts each body's observed count against its declared one, so a second
/// field-token occurrence slipped into an exempt body reds. **Stated as the rule
/// and not as a cardinality:** an earlier draft read "exactly three", and phase 1
/// added a fourth reader to the family in the same change that routed the
/// declared instruments, which is precisely how a count in this file goes stale.
const EXEMPT_DEFINING_MODULE: &[(&str, usize, &str)] = &[
    (
        "by_default_controller",
        1,
        "THE read path. Every other in-module read is routed through it; this body is \
         where the field is read, by construction.",
    ),
    (
        "replace_controller",
        1,
        "THE write path (CR 901.10b). A write asks no question and must live somewhere.",
    ),
];

/// BUCKET (a)'s DECLARED MEMBERS — raw occupancies of the governed field inside
/// inline `#[cfg(test)]` modules in walked `src/` roots that **cannot be routed
/// without deleting the evidence phase 1 exists to produce**.
///
/// **BUCKET (a) IS A ROUTING-PASS RESIDUE, NOT A TREE PROPERTY, and the two have
/// very different cardinalities.** What this constant and `BUCKET_A_ROUTED`
/// between them record is the set of sites the phase's routing pass ENCOUNTERED
/// in inline test modules and had to decide about. **The SPLIT between the two
/// lists moves as sites route, and is stated as a rule rather than as a pair of
/// figures**, per this module's standing convention that any per-site figure
/// here goes stale the moment a site routes: their UNION is the pass's
/// bookkeeping, and neither list's cardinality — nor the union's — is a claim
/// about how many such raw occupancies exist in the tree. The tree-property
/// reading is measured, with its bounds, at
/// `bucket_a_is_empty_of_undeclared_members`, and it is far larger. The
/// distinction matters because this residual's closure is attributed to phase 2
/// and phase 3 BY NAME, and a planner reading the union's size as the size of
/// the blind spot would size its own work from a bookkeeping total.
///
/// **EMPTY, WHICH IS A DECLARED OUTCOME AND NOT A RETIREMENT.**
/// Phase 1 routed all three of this list's former members — the replica's
/// payload fold in `phase-ai/src/planner/mod.rs` and the two
/// `Some(announcement.…)` assertion right-hand sides in
/// `phase-ai/src/tactical_gate.rs` — through a test-support reader that handed
/// back the same `PlayerId` bytes the raw field did, and phase 3-ii-a's widening
/// deleted that reader and respelled all three: the two assertions compare
/// against a literal `Some(P0)`, and the replica binds `Some(payload)` from
/// `by_default_controller()`. They are now `BUCKET_A_ROUTED` members,
/// which is this pair of lists working as designed rather than a weakening:
/// a declaration is a RECORD, not a closure, and routing is the better outcome
/// wherever it destroys nothing. **Each site's design reason is not lost with
/// its entry** — it is carried in-code at the site (the repair protocol in
/// `planner/mod.rs`). **The RULE is unchanged and
/// governs the next member:** a site belongs here iff its own in-code
/// declaration states that routing it through an accessor destroys the
/// instrument.
///
/// The fourth instance of the `EXEMPT` adjudication-list pattern and the THIRD of
/// its line-keyed `(file, line, reason)` sub-shape, which is why it extends an
/// existing mechanism rather than inventing one. Bucket (a)'s condition is
/// **empty of UNDECLARED members**, not "empty": "empty" admits no distinction
/// between an *unrouted* read and an *un-routable* one, and a member here is
/// un-routable. The routed members are in `BUCKET_A_ROUTED` below, the paired
/// positive that stops "declare all seven" from satisfying the condition
/// degenerately.
///
/// Each reason carries the line-keyed grammar's
/// `SHAPE AT THIS COORDINATE: \`<fragment>\`` segment, which is the mechanical
/// half of the prose: the regenerability arm reads the stored file at the stored
/// line and reds unless the fragment is still there. A reason with no such
/// segment reds too — fail-closed, so the grammar cannot be escaped by omission.
const BUCKET_A_DECLARED: &[(&str, usize, &str)] = &[];

/// BUCKET (a)'s ROUTED MEMBERS — V-30's MANDATORY PAIRED POSITIVE.
///
/// Without it the row is satisfied by DECLARING ALL SEVEN, which is the
/// degenerate reading of "empty of undeclared members": a declaration is a
/// RECORD, not a closure, and declaration is the right answer only where routing
/// destroys something. Keyed on the SPELLING and its measured occupancy rather
/// than on a line, because a coordinate drifts and this file has already lost
/// four coordinates to drift.
const BUCKET_A_ROUTED: &[(&str, &str, usize)] = &[
    (
        "phase-ai/src/tactical_gate.rs",
        "assert_eq!(announcement.by_default_controller(), Some(P0));",
        2,
    ),
    (
        "phase-ai/src/tactical_gate.rs",
        "assert_eq!(additions[0].by_default_controller(), Some(P0));",
        1,
    ),
    (
        "phase-ai/src/tactical_gate.rs",
        ".replace_controller(P1);",
        1,
    ),
    // ROUTED IN PHASE 1, RESPELLED IN PHASE 3-ii-a. These three were
    // `BUCKET_A_DECLARED` members before phase 1 routed them, each declared there
    // because its obvious accessor spelling (folding the `Option`, or comparing
    // two `Option` reads) destroys the instrument. Phase 1 routed them through a
    // test-support reader that returned the seat itself; widening the field
    // deleted that reader, and each is now spelled without it. The two
    // `tactical_gate.rs` sites compare against a literal `Some(P0)`, which pins
    // the assertion's left-hand side to `Some` and pins that side's payload, so
    // the register's stated fail-open —
    // "replace it with a second `Option`-returning accessor call and `None ==
    // None` satisfies the assertion" — does not arise. The replica binds
    // `Some(payload)` from `by_default_controller()` and folds the payload, so the
    // digest fold still folds the payload. Keyed on the SPELLING and its measured
    // occupancy, never on a line. What this list exists to detect is DE-ROUTING —
    // a member that lost its accessor — and the spelling at its measured
    // occupancy detects that. The fold's own shape is pinned by the test
    // the site belongs to, whose assertion is a digest equality against
    // production.
    (
        "phase-ai/src/planner/mod.rs",
        "if let Some(payload) = entry.by_default_controller() {",
        1,
    ),
    (
        "phase-ai/src/tactical_gate.rs",
        "assert_eq!(entry.by_default_controller(), Some(P0));",
        2,
    ),
];

// ---------------------------------------------------------------------------
// The walk
// ---------------------------------------------------------------------------

/// The four walked reader roots. The engine-only boundary the house single-root
/// pattern yields is **insufficient and silently green**, because this hazard's
/// sites straddle crates.
fn reader_roots() -> Vec<(&'static str, PathBuf)> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    vec![
        ("engine/src", manifest.join("src")),
        (
            "phase-ai/src",
            manifest.join("..").join("phase-ai").join("src"),
        ),
        (
            "manabrew-compat/src",
            manifest.join("..").join("manabrew-compat").join("src"),
        ),
        (
            "phase-llm/src",
            manifest.join("..").join("phase-llm").join("src"),
        ),
    ]
}

/// The type's declaring file — the defining-module key's whole reach.
fn defining_module_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("types")
        .join("game_state.rs")
}

/// Reader-key needles: the CALL spelling of each reader name — an identifier
/// immediately followed by `(`, with a leading dot only where one is wanted.
/// "The METHOD-CALL spelling" was this line's earlier wording and is false of
/// the dotless members below, which name free functions EXCEPT for
/// `targeting_source_controller(` — itself a method, whose dot is dropped on
/// purpose so the key matches that name through any receiver.
const READER_NEEDLES: &[&str] = &[
    ".by_default_controller(",
    "stack_object_controller(",
    "announcement_window_controller(",
    // A WRAPPER whose return re-exports the `Option` is a term-6 site, and its
    // closure obligation's `keyed` shape requires that the destination's own name
    // JOINS this key — so a `keyed` claim at a wrapper is only true if the
    // wrapper's name is here. Without it the claim asserts self-maintenance the
    // instrument does not provide, and a NEW consumer asking a second question
    // would not red. `targeting_source_controller`'s consumers ask about a stack
    // source's controller, so they are inside this hazard's class.
    "targeting_source_controller(",
];

/// Reader-key occupancies that are the AUTHORITY'S OWN SELF-REFERENCE rather
/// than a consumer of it — each an ADJUDICATION with its measured reason, in the
/// `EXEMPT` shape, not a suppression.
const READER_KEY_SELF_REFERENCE_EXEMPT: &[(&str, usize, &str)] = &[(
    "engine/src/game/triggers.rs",
    796,
    "The authority's OWN FIRST RUNG, not a consumer of it: inside \
     `targeting_source_controller`'s body this line carries the method-call half of \
     `self.overlay.targeting_source_controller(source_id)` — the receiver `self.overlay` \
     sits on the line ABOVE, this coordinate being the `rustfmt`-split continuation, which \
     is why the machine-consumed fragment below is the call alone and not the whole \
     expression — a call to the OVERLAY's \
     same-named INHERENT method, which answers from the prepared-activation overlay and \
     reads no `StackEntry` at all. It is the same self-reference class as the \
     function's own declaration line, which this key already drops by its `fn `-prefix \
     rule; the only difference is that this rung is spelled as a CALL rather than as a \
     DECLARATION, so the `fn `-prefix rule cannot drop it and this key has to adjudicate \
     it instead. \
     Classifying it would require assigning a term to a question about a DIFFERENT \
     authority's answer, which is not this vocabulary's subject. The site that DOES \
     need a term is the wrapper's single production consumer, and it carries one. \
     SHAPE AT THIS COORDINATE: `.targeting_source_controller(source_id)`",
)];

/// Writer-key needle: the write authority's method-call spelling.
const WRITER_NEEDLE: &str = ".replace_controller(";

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Key {
    Read,
    DefMod,
    Write,
}

#[derive(Clone, Debug)]
struct Member {
    file: String,
    line: usize,
    key: Key,
    /// The tag block that classifies it, if any.
    tag: Option<String>,
}

/// A classification tag found in a file's comment half.
#[derive(Clone, Debug)]
struct Tag {
    /// 1-based line the tag's block ENDS on — the window is measured from here.
    end_line: usize,
    text: String,
    /// Whether the tag's own line carries code (a trailing-comment tag).
    trailing: bool,
}

impl Tag {
    /// The run's LAST keyed head onwards — the head NEAREST the member line.
    ///
    /// **A MERGED RUN CAN CARRY MORE THAN ONE HEAD, AND A WHOLE-RUN `contains`
    /// ATTRIBUTES ANY OF THEM TO THE MEMBER BELOW.** [`tags_in_source`] joins a
    /// maximal whole-line comment run into ONE tag deliberately —
    /// [`declared_closure_shape`] depends on that merge, since such a run can
    /// carry two declarations — so the merge stays, and the predicates that must
    /// be keyed to ONE head take this instead of [`Tag::text`]. The member line
    /// sits immediately below the run's end, so the head governing it is the
    /// LAST one.
    ///
    /// MEASURED when this narrowing landed, and stated as the finding rather than
    /// as a total that every new tag moves: among the `CTRL`-bearing runs in the
    /// four walked roots, the one run then carrying more than one head
    /// (`game/layers.rs`'s `read 6` + `read alias` run) carries no `5-K`/`5-P`
    /// head — so no
    /// live verdict changes and the narrowing is **latent**, which is why it is a
    /// narrowing rather than a repair. The shape it forecloses: a `5-K` head
    /// higher in a run licensing an assert-present on a member whose own head
    /// names a different term. Its paired negative is the multi-head leg in
    /// `planted_inputs_discriminate_every_arm`.
    fn nearest_head(&self) -> &str {
        // Derived from `heads` rather than from its own `rfind`, so the "last
        // head" this returns and the "every head" the grammar arms iterate
        // cannot drift apart. Byte-identical to the `rfind` form it replaces:
        // the final segment runs from the last marker to the text's end.
        self.heads().last().unwrap_or(&self.text)
    }

    /// EVERY head's OWN segment, in run order — each from its own `CTRL `
    /// marker up to the next one, or to the run's end.
    ///
    /// **WHICH ACCESSOR A PREDICATE TAKES IS DECIDED BY WHETHER ITS SUBJECT IS A
    /// MEMBER OR A TAG, AND THE TWO WRONG CHOICES FAIL OPEN IN OPPOSITE
    /// DIRECTIONS.** A predicate keyed to a MEMBER LINE takes
    /// [`Tag::nearest_head`], because exactly one head governs the member below
    /// the run. A predicate whose subject is the TAG GRAMMAR ranges over every
    /// tag in a file and must therefore check EACH head against ITS OWN segment:
    /// read over the merged [`Tag::text`] one head's missing token is satisfied
    /// by a NEIGHBOURING head's text, while read over [`Tag::nearest_head`]
    /// alone every head but the last goes UNCHECKED. Neither of those is a
    /// narrowing of the other — one over-licenses and one under-inspects — so
    /// the grammar arms take this, which closes both at once.
    ///
    /// MEASURED when this narrowing landed, over the `CTRL`-bearing tags in the
    /// four walked roots: every tag but one carried one head, and that one
    /// (`game/layers.rs`'s `read 6` + `read alias` run) carries two, neither a
    /// `read 5`, `read 3` or `absence=TRUE` head — so all three grammar arms
    /// returned the SAME verdicts under all three readings at that tree, and this
    /// is a narrowing rather than a repair of a live defect. Its paired
    /// negatives are the two merged-run legs in
    /// [`planted_inputs_discriminate_every_arm`], which plant a run whose heads
    /// disagree and assert that each head is judged on its own segment.
    /// (A FORWARD iterator, not a double-ended one, and that is a language
    /// constraint rather than a choice: `MatchIndices` over a `&str` PATTERN is
    /// not `DoubleEndedIterator`, because `StrSearcher` implements no
    /// `DoubleEndedSearcher` — a multi-byte needle cannot be reverse-searched
    /// unambiguously. So [`Tag::nearest_head`] takes `Iterator::last`, which is
    /// a full forward walk of a head count measured at one or two.)
    fn heads(&self) -> impl Iterator<Item = &str> + '_ {
        let text = self.text.as_str();
        text.match_indices("CTRL ").map(move |(at, _)| {
            let seg = &text[at..];
            // The NEXT marker, searched past this one so a head cannot end
            // itself. `None` is the run's last head and takes the whole tail.
            match seg["CTRL ".len()..].find("CTRL ") {
                Some(next) => &seg[.."CTRL ".len() + next],
                None => seg,
            }
        })
    }
}

/// Whether a line's comment half opens a `//` comment.
fn comment_half(line: &str) -> &str {
    let (_, hi) = code_span(line);
    &line[hi..]
}

fn is_whole_line_comment(line: &str) -> bool {
    code(line).trim().is_empty() && comment_half(line).trim_start().starts_with("//")
}

fn has_trailing_comment(line: &str) -> bool {
    !code(line).trim().is_empty() && comment_half(line).trim_start().starts_with("//")
}

/// Every tag in a source text.
///
/// A tag is **one keyed head** (a line whose comment half carries `CTRL `),
/// optionally **continued** on the immediately PRECEDING whole-line `//` lines of
/// the same contiguous comment block. It satisfies the window when the block's
/// LAST line is the member's own line or the line immediately above it — so a
/// tag whose keyed head sits three or more lines above its member COUNTS, while a
/// LONE tag line two lines above does NOT (its block's last line is two lines up).
fn tags_in_source(src: &str) -> Vec<Tag> {
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::new();
    // Trailing-comment tags: the block is the member's own line.
    for (i, line) in lines.iter().enumerate() {
        if has_trailing_comment(line) && comment_half(line).contains("CTRL ") {
            out.push(Tag {
                end_line: i + 1,
                text: comment_half(line).to_string(),
                trailing: true,
            });
        }
    }
    // Whole-line comment runs: collect each maximal run, keep those with a head.
    let mut i = 0usize;
    while i < lines.len() {
        if !is_whole_line_comment(lines[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < lines.len() && is_whole_line_comment(lines[i]) {
            i += 1;
        }
        let run = &lines[start..i];
        let text: String = run
            .iter()
            .map(|l| comment_half(l).trim())
            .collect::<Vec<_>>()
            .join(" ");
        if text.contains("CTRL ") {
            out.push(Tag {
                end_line: i, // 1-based index of the run's last line
                text,
                trailing: false,
            });
        }
    }
    out.sort_by_key(|t| t.end_line);
    out
}

/// Does `code` hold `needle` as a CALL rather than as a DEFINITION?
///
/// A free function's definition line contains its own call spelling
/// (`pub fn stack_object_controller(`), which is not a call site. The exclusion
/// is exact: the needle is a definition occurrence iff it is immediately preceded
/// by `fn `.
///
/// **THE EXCLUSION ALSO DROPS METHOD DEFINITION LINES, and the example above
/// does not show that — stated because the motivating case is the narrower
/// one.** `game/triggers.rs` holds BOTH of `targeting_source_controller`'s
/// definition lines — the overlay's inherent method and the trigger view's
/// wrapper — and each is a `fn targeting_source_controller(` line carrying a
/// reader needle, so each is dropped by this same rule. Named by symbol rather
/// than by coordinate, because a line number here would be a pin this arm's
/// population can drift out from under.
fn call_occurrences(code_half: &str, needle: &str) -> usize {
    let mut n = 0;
    let mut from = 0usize;
    while let Some(rel) = code_half[from..].find(needle) {
        let at = from + rel;
        if !code_half[..at].ends_with("fn ") {
            n += 1;
        }
        from = at + 1;
    }
    n
}

/// Receiver-qualified raw assignment to the field on a `StackEntry` receiver.
///
/// Class A: a receiver named `entry` / `top` / `stack_entry`, optionally with an
/// `…_` prefix. Class B: an index or call tail (`]` / `)`) on a line that also
/// names `.stack` — the index/chain-aware half a `\b`-anchored receiver pattern
/// cannot reach.
fn raw_write_occurrences(code_half: &str) -> usize {
    let mut n = 0;
    let hay = code_half.as_bytes();
    let mut from = 0usize;
    while let Some(rel) = code_half[from..].find(".controller") {
        let at = from + rel;
        from = at + 1;
        let tail = &code_half[at + ".controller".len()..];
        // must be an assignment, not a comparison, and not a longer identifier
        if tail.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let after = tail.trim_start();
        if !after.starts_with('=') || after.starts_with("==") {
            continue;
        }
        let mut s = at;
        while s > 0 && (hay[s - 1].is_ascii_alphanumeric() || hay[s - 1] == b'_') {
            s -= 1;
        }
        let recv = &code_half[s..at];
        let class_a = {
            let base = recv.rsplit('_').next().unwrap_or(recv);
            matches!(base, "entry" | "top" | "stack_entry")
        };
        let class_b = recv.is_empty()
            && (code_half[..at].ends_with(']') || code_half[..at].ends_with(')'))
            && code_half.contains(".stack");
        if class_a || class_b {
            n += 1;
        }
    }
    n
}

/// One occupancy of a controllerless-push constructor spelling in a file's text.
#[derive(Clone, PartialEq, Eq, Debug)]
struct PushOccupancy {
    /// Root-prefixed path, as the walk names it (`phase-ai/src/planner/mod.rs`).
    file: String,
    /// 1-based line of the occupancy.
    line: usize,
    /// The `PUSH_AUTHORITY_NEEDLES` spelling found there.
    needle: String,
    /// `enclosing_fn(src, line)`.
    enclosing_fn: Option<String>,
    /// The file's LAST line whose code half trims to `#[cfg(test)]`; `None` when it has none,
    /// which guard 2 refuses.
    last_cfg_test_line: Option<usize>,
}

/// The occupancies of a controllerless-push constructor spelling in one file's
/// text, production or test: one per line whose code half carries the spelling
/// (a second call on the same line adds none), each a `PushOccupancy` carrying
/// what `push_occupancy_class` decides on.
///
/// AT MODULE SCOPE SO THE PLANTED ARM EXERCISES THE SAME DETECTOR, and that is a
/// requirement rather than a tidiness: no production occupancy exists before
/// parent-charter 3c, so a production push reaches this detector only as a
/// plant, and a detector the plant could not reach would leave the arm green
/// over a walk with no production member — green with its predicate inverted.
fn push_occupancies_in_source(rel: &str, src: &str) -> Vec<PushOccupancy> {
    let last_cfg_test_line = src
        .lines()
        .enumerate()
        .filter(|(_, line)| code(line).trim() == "#[cfg(test)]")
        .map(|(i, _)| i + 1)
        .last();
    let mut out = Vec::new();
    for (i, line) in src.lines().enumerate() {
        let half = code(line);
        for needle in PUSH_AUTHORITY_NEEDLES {
            if half.contains(needle) {
                out.push(PushOccupancy {
                    file: rel.to_string(),
                    line: i + 1,
                    needle: (*needle).to_string(),
                    enclosing_fn: enclosing_fn(src, i + 1),
                    last_cfg_test_line,
                });
            }
        }
    }
    out
}

/// The class `push_occupancy_class` puts an occupancy in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PushOccupancyClass {
    /// Its file is a declared push authority.
    DeclaredAuthority,
    /// Its file and enclosing `fn` match a fixture row, after the file's last
    /// `#[cfg(test)]`.
    RosteredFixture,
    /// Neither; the arm reds on it.
    Undeclared,
}

/// Which class an occupancy is in: a declared push authority (its file is in
/// `CONTROLLERLESS_PUSH_AUTHORITIES`), a rostered test fixture (its file and
/// enclosing `fn` match a `CONTROLLERLESS_FIXTURE_AUTHORITIES` row, and its line
/// follows the file's last `#[cfg(test)]`), or undeclared. Only `Undeclared` reds
/// here; a rostered `fn`'s occurrence count is the count fn's.
///
/// Module scope for the same reason as the detector above: the real arm and the
/// plant must share the DECISION and not merely the detection, or the plant
/// witnesses a predicate the arm does not use.
fn push_occupancy_class(
    occ: &PushOccupancy,
    authorities: &[(&str, &str)],
    fixtures: &[(&str, &str, usize, &str)],
) -> PushOccupancyClass {
    if authorities.iter().any(|(file, _)| *file == occ.file) {
        return PushOccupancyClass::DeclaredAuthority;
    }
    // Guard 1: the file AND the enclosing `fn` match a row.
    let rostered = fixtures
        .iter()
        .any(|(file, f, _, _)| *file == occ.file && occ.enclosing_fn.as_deref() == Some(*f));
    // Guard 2: the line follows the file's LAST `#[cfg(test)]`.
    let after_last_cfg_test = occ.last_cfg_test_line.is_some_and(|last| occ.line > last);
    if rostered && after_last_cfg_test {
        PushOccupancyClass::RosteredFixture
    } else {
        PushOccupancyClass::Undeclared
    }
}

/// Guard 3: every fixture row's declared occupancy count against the occupancies
/// observed in that file and `fn`, whatever their class. Iterates the ROSTER
/// ROWS, not the observed groups, so a row whose `fn` lost its call observes 0
/// and still reports.
fn fixture_count_mismatches(
    occs: &[PushOccupancy],
    fixtures: &[(&str, &str, usize, &str)],
) -> Vec<DeclaredCountMismatch> {
    fixtures
        .iter()
        .filter_map(|(file, f, declared, _)| {
            let observed = occs
                .iter()
                .filter(|occ| occ.file == *file && occ.enclosing_fn.as_deref() == Some(*f))
                .count();
            (observed != *declared).then(|| DeclaredCountMismatch {
                site: format!("{file}::{f}"),
                observed,
                declared: *declared,
            })
        })
        .collect()
}

/// The files a declared push authority and a fixture row share. The two rosters
/// must be disjoint: a file is either a production push authority or a fixture
/// file, never both.
fn rosters_sharing_a_file(
    authorities: &[(&str, &str)],
    fixtures: &[(&str, &str, usize, &str)],
) -> Vec<String> {
    let shared: BTreeSet<String> = fixtures
        .iter()
        .filter(|(file, _, _, _)| authorities.iter().any(|(a, _)| a == file))
        .map(|(file, _, _, _)| (*file).to_string())
        .collect();
    shared.into_iter().collect()
}

/// A declared occurrence count the tree does not hold. `site` is the exempt
/// body's `fn` name for an `EXEMPT_DEFINING_MODULE` row, and `file::fn` for a
/// `CONTROLLERLESS_FIXTURE_AUTHORITIES` row.
#[derive(Clone, PartialEq, Eq, Debug)]
struct DeclaredCountMismatch {
    site: String,
    observed: usize,
    declared: usize,
}

/// Each `EXEMPT_DEFINING_MODULE`-shaped row's declared count of field-token
/// occurrences against the occurrences observed in the body of that name:
/// `defining_module_occurrences` over each line's code half, grouped by
/// `enclosing_fn`. Iterates the ROSTER ROWS, so a renamed or deleted body
/// observes 0 and still reports.
fn exempt_occurrence_mismatches(
    src: &str,
    roster: &[(&str, usize, &str)],
) -> Vec<DeclaredCountMismatch> {
    let mut observed: BTreeMap<String, usize> = BTreeMap::new();
    for (i, line) in src.lines().enumerate() {
        let n = defining_module_occurrences(code(line));
        if n == 0 {
            continue;
        }
        if let Some(f) = enclosing_fn(src, i + 1) {
            *observed.entry(f).or_default() += n;
        }
    }
    roster
        .iter()
        .filter_map(|(name, declared, _)| {
            let observed = observed.get(*name).copied().unwrap_or(0);
            (observed != *declared).then(|| DeclaredCountMismatch {
                site: (*name).to_string(),
                observed,
                declared: *declared,
            })
        })
        .collect()
}

/// Field-token access on a `StackEntry` receiver, for the defining-module key.
fn defining_module_occurrences(code_half: &str) -> usize {
    let mut n = 0;
    let hay = code_half.as_bytes();
    let mut from = 0usize;
    while let Some(rel) = code_half[from..].find(".controller") {
        let at = from + rel;
        from = at + 1;
        if code_half[at + ".controller".len()..]
            .starts_with(|c: char| c.is_alphanumeric() || c == '_')
        {
            continue;
        }
        let mut s = at;
        while s > 0 && (hay[s - 1].is_ascii_alphanumeric() || hay[s - 1] == b'_') {
            s -= 1;
        }
        let recv = &code_half[s..at];
        let base = recv.rsplit('_').next().unwrap_or(recv);
        // `self` is in this key's receiver set and NOT in the writer key's.
        //
        // STATED AS THE RULE AND NOT AS A CARDINALITY, for exactly the reason
        // `EXEMPT_DEFINING_MODULE`'s rustdoc already records for the sibling
        // claim: a count of that family written into this file goes stale the
        // next time the family gains a member. This comment is the copy that
        // was MISSED when that repair was made — it read "exactly THREE" while
        // the declaring file already held a fourth occurrence, inside the very
        // helper whose job is to refuse stale cardinalities. No replacement
        // number is planted here, because the number is not what the admission
        // rests on.
        //
        // THE IDENTITY, which is what it rests on: every `self.controller`
        // occurrence in the declaring file is a body of the accessor family or
        // of the write authority, and `EXEMPT_DEFINING_MODULE` adjudicates that
        // membership one named member at a time. So each one this receiver set
        // admits is already an adjudicated survivor: admitting `self` costs ZERO
        // precision here, while WITHOUT it this key reaches none of them and is
        // vacuous — which would leave its own M1 arm unprovable.
        if matches!(base, "entry" | "top" | "stack_entry" | "self") {
            n += 1;
        }
    }
    n
}

/// Classify one file's members against its tags.
fn members_in_file(rel: &str, src: &str, keys: &[Key]) -> (Vec<Member>, Vec<Tag>) {
    let tags = tags_in_source(src);
    // window index: a member on line L is classified by a tag whose block ends on
    // L (trailing) or L-1 (whole-line run immediately above).
    let mut by_end: BTreeMap<usize, &Tag> = BTreeMap::new();
    for t in &tags {
        by_end.insert(t.end_line, t);
    }
    let mut members = Vec::new();
    let mut used: BTreeSet<usize> = BTreeSet::new();
    for (i, line) in src.lines().enumerate() {
        let ln = i + 1;
        let half = code(line);
        let mut hits: Vec<Key> = Vec::new();
        if keys.contains(&Key::Read) {
            for needle in READER_NEEDLES {
                for _ in 0..call_occurrences(half, needle) {
                    hits.push(Key::Read);
                }
            }
        }
        if keys.contains(&Key::Write) {
            for _ in 0..call_occurrences(half, WRITER_NEEDLE) {
                hits.push(Key::Write);
            }
            for _ in 0..raw_write_occurrences(half) {
                hits.push(Key::Write);
            }
        }
        if keys.contains(&Key::DefMod) {
            for _ in 0..defining_module_occurrences(half) {
                hits.push(Key::DefMod);
            }
        }
        if hits.is_empty() {
            continue;
        }
        let tag = by_end
            .get(&ln)
            .filter(|t| t.trailing)
            .or_else(|| by_end.get(&ln.saturating_sub(1)).filter(|t| !t.trailing))
            .map(|t| {
                used.insert(t.end_line);
                t.text.clone()
            });
        for key in hits {
            members.push(Member {
                file: rel.to_string(),
                line: ln,
                key,
                tag: tag.clone(),
            });
        }
    }
    let orphans = tags
        .into_iter()
        .filter(|t| !used.contains(&t.end_line))
        .collect();
    (members, orphans)
}

/// The whole reader-and-writer population, plus per-root tallies and orphan tags.
struct Census {
    members: Vec<Member>,
    orphans: Vec<(String, Tag)>,
    per_root: BTreeMap<&'static str, (usize, usize)>,
    push_occupancies: Vec<PushOccupancy>,
}

fn walk_census() -> Census {
    let mut members = Vec::new();
    let mut orphans = Vec::new();
    let mut per_root = BTreeMap::new();
    let mut push_occupancies = Vec::new();
    for (prefix, root) in reader_roots() {
        let mut files = 0usize;
        let mut count = 0usize;
        for path in rs_files(&root) {
            files += 1;
            let src =
                std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
            let rel = format!(
                "{prefix}/{}",
                path.strip_prefix(&root)
                    .expect("walked path is under its root")
                    .to_string_lossy()
                    .replace('\\', "/")
            );
            let (m, o) = members_in_file(&rel, &src, &[Key::Read, Key::Write]);
            count += m.iter().filter(|x| x.key == Key::Read).count();
            // Drop the adjudicated typed exemptions — an ADJUDICATION with a
            // measured reason, never a silent suppression.
            let m: Vec<Member> = m
                .into_iter()
                .filter(|x| {
                    !(x.key == Key::Write
                        && WRITER_KEY_TYPED_EXEMPT
                            .iter()
                            .any(|(f, l, _)| *f == rel && *l == x.line))
                        && !(x.key == Key::Read
                            && READER_KEY_SELF_REFERENCE_EXEMPT
                                .iter()
                                .any(|(f, l, _)| *f == rel && *l == x.line))
                })
                .collect();
            members.extend(m);
            orphans.extend(o.into_iter().map(|t| (rel.clone(), t)));
            push_occupancies.extend(push_occupancies_in_source(&rel, &src));
        }
        per_root.insert(prefix, (files, count));
    }
    // The defining-module key — one file, its own reach.
    let dm = defining_module_file();
    let src = std::fs::read_to_string(&dm).unwrap_or_else(|e| panic!("read {dm:?}: {e}"));
    let (m, _o) = members_in_file("engine/src/types/game_state.rs", &src, &[Key::DefMod]);
    members.extend(m);
    Census {
        members,
        orphans,
        per_root,
        push_occupancies,
    }
}

/// Resolve a root-prefixed relative path (`phase-ai/src/planner/mod.rs`) to a
/// real path, using the walk's own root table so a stored file and a walked
/// member name the same thing by construction. `None` is fail-CLOSED: an
/// unresolvable stored path reds.
fn resolve_rel(rel: &str) -> Option<PathBuf> {
    for (prefix, root) in reader_roots() {
        if let Some(tail) = rel
            .strip_prefix(prefix)
            .and_then(|tail| tail.strip_prefix('/'))
        {
            return Some(root.join(tail));
        }
    }
    None
}

/// The in-prose shape anchor of a line-keyed `reason`: the backticked fragment
/// after `SHAPE AT THIS COORDINATE:`.
///
/// THE ANCHOR LIVES INSIDE THE PROSE RATHER THAN IN A FOURTH TUPLE SLOT, so the
/// mechanical half and the human half of a reason are literally the same string
/// and CANNOT drift apart. This is the same in-prose grammar the tag arms already
/// enforce (`warrant:`, `uses:`, `Admitted kind set: {`), so it adds no
/// mechanism.
fn shape_anchor(reason: &str) -> Option<&str> {
    let rest = reason.split("SHAPE AT THIS COORDINATE:").nth(1)?;
    let open = rest.find('`')? + 1;
    let close = rest[open..].find('`')?;
    Some(&rest[open..open + close])
}

/// Does a stored coordinate still exhibit the shape its own `reason` declares?
///
/// At module scope so the planted legs exercise THE SAME predicate the arm uses.
/// Fail-closed in three directions: a reason declaring no shape reds, a
/// coordinate past the end of the file reds, and a line no longer carrying the
/// fragment reds.
fn coordinate_still_matches_its_reason(
    src: &str,
    line: usize,
    reason: &str,
) -> Result<String, String> {
    let Some(anchor) = shape_anchor(reason) else {
        return Err(
            "reason carries no `SHAPE AT THIS COORDINATE: `<fragment>`` segment, so its \
             stored coordinate is a bare numeral nothing can regenerate"
                .to_string(),
        );
    };
    let Some(text) = src.lines().nth(line.saturating_sub(1)) else {
        return Err(format!("stored line {line} is past the end of the file"));
    };
    if code(text).contains(anchor) {
        Ok(anchor.to_string())
    } else {
        Err(format!(
            "stored line {line} NO LONGER exhibits its reason's declared shape \
             `{anchor}`; it reads `{}`. A stored coordinate whose line no longer \
             matches its reason is a PHASE-1 ESCAPE: an edit above the coordinate has \
             drifted a DIFFERENT site into an adjudication written for this one, and \
             the exemption now covers something nobody adjudicated",
            code(text).trim()
        ))
    }
}

/// What one line-keyed entry's PER-ENTRY STEP concluded.
///
/// AT MODULE SCOPE, and that is a REQUIREMENT rather than tidiness: while this
/// step lived inside the arm body, the planted group's accumulator
/// RE-IMPLEMENTED it — destructuring the stored `file` away, never calling
/// [`resolve_rel`], and counting every entry as examined — so the legs exercised
/// a local copy of the population rule while the arm's own resolve limb had no
/// leg at all. This is the lift [`term_3_head_defects`] got, applied to the arm
/// that lift left next door.
///
/// **THE EXAMINED/NOT-EXAMINED DISTINCTION IS CARRIED IN THE TYPE** rather than
/// left to each caller to remember, because it is the whole of the arm's
/// non-vacuity: the reach-guard counts examined entries, so a caller that
/// counted an unreachable stored path as examined would make a vacuous arm look
/// reached.
#[derive(Debug, PartialEq, Eq)]
enum LineKeyedOutcome {
    /// Resolved, examined, and the stored coordinate still exhibits the shape its
    /// own `reason` declares.
    Matches,
    /// Resolved and examined, but the stored line no longer exhibits that shape.
    /// Carries [`coordinate_still_matches_its_reason`]'s own account of the drift
    /// rather than a second rendering of it.
    Drifted(String),
    /// NOT examined: the stored `file` resolves to no walked root, so there is no
    /// source to read it against and the stored coordinate is one nothing can
    /// regenerate.
    UnresolvedFile,
}

impl LineKeyedOutcome {
    /// Was the entry EXAMINED? The reach-guard counts these and only these.
    fn examined(&self) -> bool {
        !matches!(self, Self::UnresolvedFile)
    }

    /// Is this outcome a defect? The arm RENDERS each variant instead of calling
    /// this, for the reason the term-3 and term-5 verdicts give: the failure
    /// message is prose, the SHAPE is what the grammar closes, and a leg
    /// asserting on prose would pin the prose.
    fn is_defect(&self) -> bool {
        !matches!(self, Self::Matches)
    }
}

/// One line-keyed entry's verdict, over a source the caller has ALREADY resolved.
///
/// `src` is `None` for exactly one input — an entry whose stored `file` resolves
/// to no walked root. Taking the source rather than the path is what lets a
/// planted leg reach the resolve limb without a file on disk: the path produced
/// by [`resolve_rel`] is never read by this step, only its existence decided.
fn line_keyed_entry_outcome(src: Option<&str>, line: usize, reason: &str) -> LineKeyedOutcome {
    let Some(src) = src else {
        return LineKeyedOutcome::UnresolvedFile;
    };
    match coordinate_still_matches_its_reason(src, line, reason) {
        Ok(_) => LineKeyedOutcome::Matches,
        Err(why) => LineKeyedOutcome::Drifted(why),
    }
}

/// The LINE-KEYED constants, BY THE RULE THAT DECIDES MEMBERSHIP rather than by a
/// list of coordinates: a constant is line-keyed **iff its stored `usize` is
/// consumed against a member's `x.line`**. Three qualify —
/// `WRITER_KEY_TYPED_EXEMPT` and `READER_KEY_SELF_REFERENCE_EXEMPT` (both
/// consumed in `walk_census`'s population filter) and `BUCKET_A_DECLARED`.
///
/// Keyed on the CONSTANTS and not on their contents, so a new entry in any of
/// them is covered on arrival and the arm below asserts NO cardinality.
///
/// **`FIVE_K_CALLER_COMPOSED` IS NOT ONE OF THEM AND MUST NOT BE ADDED HERE.**
/// Its `usize` is a measured CALLER COUNT, not a coordinate: read literally this
/// arm would read `stack.rs` at lines 3 and 2 and red spuriously; read sensibly
/// it would skip the constant, and the arm would then be green over a declared
/// member it never checked — a fail-open indistinguishable from a correct arm. It
/// is already mechanized, and better:
/// `caller_composed_5k_rosters_still_match_the_tree` re-counts its call sites
/// with the same grep that produced the figure, and a caller count cannot go
/// stale under an edit above a coordinate, there being no coordinate.
fn line_keyed_entries() -> Vec<(&'static str, &'static str, usize, &'static str)> {
    let mut out = Vec::new();
    for (file, line, reason) in WRITER_KEY_TYPED_EXEMPT {
        out.push(("WRITER_KEY_TYPED_EXEMPT", *file, *line, *reason));
    }
    for (file, line, reason) in READER_KEY_SELF_REFERENCE_EXEMPT {
        out.push(("READER_KEY_SELF_REFERENCE_EXEMPT", *file, *line, *reason));
    }
    for (file, line, reason) in BUCKET_A_DECLARED {
        out.push(("BUCKET_A_DECLARED", *file, *line, *reason));
    }
    out
}

/// The enclosing `fn` name for a line, resolved by scanning upward for the
/// nearest `fn <name>` at any indent. Approximate by design and used only for
/// roster membership and EXEMPT matching, never for classification.
fn enclosing_fn(src: &str, line: usize) -> Option<String> {
    let lines: Vec<&str> = src.lines().collect();
    for i in (0..line.min(lines.len())).rev() {
        let half = code(lines[i]);
        if let Some(rest) = half.split("fn ").nth(1) {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    None
}

/// The 1-based line on which the `fn` body enclosing `line` CLOSES, by brace
/// counting over CODE HALVES from the enclosing `fn`'s own line (found by the
/// same upward scan `enclosing_fn` uses).
///
/// Approximate in exactly two declared ways, and used to BOUND a window —
/// never for classification. (1) A brace inside a string or character literal
/// counts, because `code` strips comments and not literals. (2) A line at
/// MODULE scope resolves to the PRECEDING `fn`'s closing brace, which is
/// *before* the line asked about.
///
/// **WHAT (2) MEANS FOR A CALLER IS NOT UNIFORM, AND THAT IS WHY IT IS STATED
/// HERE RATHER THAN AT ONE CALL SITE.** For an alias tag's LICENCE window an
/// empty window licenses nothing, which is fail-CLOSED and needs no arm. For
/// [`reader_chained_tail`]'s SCAN window an empty window scans nothing, which
/// is fail-OPEN — so that caller must not silently accept a bound at or before
/// the line it asked about, and does not: it reports
/// [`ChainTailLimit::NoEnclosingFnBody`] instead. A single approximation with
/// two opposite directions at two call sites is exactly the shape that gets
/// inherited as "declared" by the caller it was not declared for.
fn enclosing_fn_body_end(src: &str, line: usize) -> Option<usize> {
    enclosing_fn_body_end_in(&src.lines().collect::<Vec<_>>(), line)
}

/// [`enclosing_fn_body_end`] over an ALREADY-SPLIT line slice.
///
/// The single authority; the `&str` form above delegates to it. Two entry
/// points rather than two implementations because the two callers hold
/// different things: the alias arm holds the whole source text, while the
/// no-totaling arm is mid-walk over a `Vec<&str>` it must not re-split per
/// reader site. Deriving a bound by a different rule than the one that
/// validates an alias window is how two windows silently disagree.
fn enclosing_fn_body_end_in(lines: &[&str], line: usize) -> Option<usize> {
    let start = (0..line.min(lines.len())).rev().find(|i| {
        code(lines[*i])
            .split("fn ")
            .nth(1)
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    })?;
    let mut depth = 0i32;
    let mut opened = false;
    for (i, raw) in lines.iter().enumerate().skip(start) {
        for c in code(raw).chars() {
            match c {
                '{' => {
                    depth += 1;
                    opened = true;
                }
                '}' => depth -= 1,
                _ => {}
            }
        }
        if opened && depth <= 0 {
            return Some(i + 1);
        }
    }
    None
}

/// The closed three absence behaviours a `WRITE` disposition may name.
///
/// The three-behaviour enumeration is the OPERATIVE TEST and this list is its
/// spelling, so a fresh spelling reds on arrival. AT MODULE SCOPE so the
/// disposition COUNT and the disposition CHECK use one list: counting `WRITE`
/// dispositions by a different rule than the one that validates them is how an
/// alias's licence window silently widens.
const WRITE_ABSENCE_BEHAVIOURS: &[&str] = &["absence=drop", "absence=skip", "absence=propagate"];

/// What ONE enumerated `WRITE` use in an `alias` tag gets wrong, if anything.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WriteUseDefect {
    /// The use names no absence behaviour from the CLOSED THREE.
    NamesNoClosedBehaviour,
    /// The use names an ADMITTING KEY, which limb (ii) permits at no write use.
    NamesAdmittingKey,
}

/// Limb (ii)'s disposition verdict over one `alias` tag's text, per `WRITE`
/// segment, in segment order.
///
/// AT MODULE SCOPE so the planted legs exercise the SAME verdict the real arm
/// uses — this file's standing requirement, and this was the last inline verdict
/// with no leg reaching it. The two plants that claimed to witness it instead
/// asserted `literal.contains(..)` over string literals authored to satisfy the
/// predicate, so neither could fail on any tree; and one of them HARDCODED the
/// three spellings, which means a FOURTH entry in `WRITE_ABSENCE_BEHAVIOURS`
/// would have left it green — the exact opposite of the comment above it, which
/// says the three-behaviour enumeration is the operative test and the spelling
/// list illustrative. This function READS the const, so the const is now
/// load-bearing for the arm and for both legs at once and a fourth spelling
/// propagates to all three.
///
/// The 200-character window is the arm's own and is carried over unchanged: a
/// `WRITE` token's disposition is looked for in the prose that FOLLOWS it, not
/// across the whole remaining tag, or a later use's behaviour would discharge an
/// earlier use's obligation.
fn write_use_defects(tag_text: &str) -> Vec<WriteUseDefect> {
    let mut out = Vec::new();
    for seg in tag_text.split("WRITE").skip(1) {
        let window: String = seg.chars().take(200).collect();
        if !WRITE_ABSENCE_BEHAVIOURS.iter().any(|b| window.contains(b)) {
            out.push(WriteUseDefect::NamesNoClosedBehaviour);
        }
        if window.contains("kind-warranted-write") {
            out.push(WriteUseDefect::NamesAdmittingKey);
        }
    }
    out
}

/// What one `alias` tag DECLARES, and the dispositions THIS CENSUS CAN SEE for
/// it — bounded by the alias's ENCLOSING FUNCTION BODY rather than by file order.
///
/// AT MODULE SCOPE AND SHARED BY BOTH ALIAS ARMS ON PURPOSE, and the sharing is
/// substantive rather than tidy: the orphan arm's licence window and the
/// enumeration arm's `uses: N` cross-check are the SAME bound read two ways. Two
/// spellings of one bound is the duplication CLAUDE.md's building-block rule
/// refuses, and the looser copy is always the one that ends up live. Module
/// scope is also what makes the bound PLANTABLE: the live tree is compliant, so
/// only planted input can separate this rule from the file-order rule it
/// replaces.
struct AliasEnumeration {
    /// The tag block's last line — its window key.
    end_line: usize,
    /// The tag's joined comment text.
    text: String,
    /// `uses: N`, **PARSED**. `None` when the tag declares no parseable `uses:
    /// <N>`, which limb (i) reds on rather than accepting the token's bare
    /// presence.
    declared: Option<usize>,
    /// `WRITE` dispositions declared INSIDE the alias tag itself, counted by the
    /// arm's own operative test — a `WRITE` segment naming one of
    /// `WRITE_ABSENCE_BEHAVIOURS` — and NOT by occurrences of the token `WRITE`,
    /// which free prose can spell without disposing of anything and which would
    /// silently shrink the licence window.
    inline_writes: usize,
    /// End-lines of the `CTRL read <term>` tags that follow the alias tag INSIDE
    /// the same `fn` body, stopping at the next alias tag. In file order.
    in_scope_reads: Vec<usize>,
    /// The `fn` body end that bounded the scan, `None` when the alias tag is not
    /// inside a `fn` body at all — in which case `in_scope_reads` is empty.
    scope_end: Option<usize>,
}

/// Every `alias` tag in one source text, with its enumeration.
fn alias_enumerations(src: &str) -> Vec<AliasEnumeration> {
    let all = tags_in_source(src);
    let mut out = Vec::new();
    for (i, tag) in all.iter().enumerate() {
        if !tag.text.contains("CTRL read alias") {
            continue;
        }
        let declared = tag
            .text
            .split("uses:")
            .nth(1)
            .and_then(|s| s.split_whitespace().next())
            .and_then(|w| w.parse::<usize>().ok());
        let inline_writes = tag
            .text
            .split("WRITE")
            .skip(1)
            .filter(|seg| {
                let window: String = seg.chars().take(200).collect();
                WRITE_ABSENCE_BEHAVIOURS.iter().any(|b| window.contains(b))
            })
            .count();
        let scope_end = enclosing_fn_body_end(src, tag.end_line);
        let mut in_scope_reads = Vec::new();
        for later in all.iter().skip(i + 1) {
            if !matches!(scope_end, Some(end) if later.end_line <= end) {
                break;
            }
            if later.text.contains("CTRL read alias") {
                break;
            }
            if later.text.contains("CTRL read ") {
                in_scope_reads.push(later.end_line);
            }
        }
        out.push(AliasEnumeration {
            end_line: tag.end_line,
            text: tag.text.clone(),
            declared,
            inline_writes,
            in_scope_reads,
            scope_end,
        });
    }
    out
}

/// The tag end-lines one source text's `alias` tags LICENSE against the orphan
/// arm: the dispositions the alias's own `uses: N` still has to account for after
/// its inline `WRITE`s, taken from INSIDE its enclosing function body.
///
/// **NEVER FROM FILE ORDER**, which is the rule this replaces. A file-order
/// window licenses "the next N tags wherever they are", so deleting a tagged use
/// arm slides the window onto unrelated tags further down a 7700-line file and
/// SUPPRESSES A GENUINE ORPHAN — exactly the failure the orphan arm exists to
/// prevent, reported as green.
fn alias_licensed_lines(src: &str) -> BTreeSet<usize> {
    let mut licensed = BTreeSet::new();
    for e in alias_enumerations(src) {
        let remaining = e.declared.unwrap_or(0).saturating_sub(e.inline_writes);
        for line in e.in_scope_reads.into_iter().take(remaining) {
            licensed.insert(line);
        }
    }
    licensed
}

// ---------------------------------------------------------------------------
// M1 / M2 / M3 over each of the three keys, plus the numbered arms
// ---------------------------------------------------------------------------

/// Every member of every key carries a classification; an unclassified one reds,
/// NAMING THE FILE AND LINE.
///
/// This is **M1** (unclassified addition), **M2** (classification removal) and
/// **M3** (same-file substitution) in one branch, and it is the same branch for
/// all three *because there is no multiset*: the predicate is per site, checked
/// where it sits, so an added member with no tag reds regardless of what was
/// removed in the same file. No count, no anchor, no re-pin.
#[test]
fn every_population_member_carries_a_classification() {
    let census = walk_census();
    let dm_src = std::fs::read_to_string(defining_module_file()).expect("read declaring file");

    let mut unclassified: Vec<String> = Vec::new();
    for m in &census.members {
        if m.key == Key::DefMod {
            // The defining-module key's survivors are adjudicated by EXEMPT
            // rather than tagged: they ARE the accessor family's bodies.
            let f = enclosing_fn(&dm_src, m.line).unwrap_or_default();
            if EXEMPT_DEFINING_MODULE.iter().any(|(name, _, _)| *name == f) {
                continue;
            }
            unclassified.push(format!(
                "{}:{} [defmod] in fn `{f}` — not an adjudicated survivor",
                m.file, m.line
            ));
            continue;
        }
        if m.tag.is_none() {
            unclassified.push(format!(
                "{}:{} [{:?}] — no tag in window",
                m.file, m.line, m.key
            ));
        }
    }
    assert!(
        unclassified.is_empty(),
        "UNCLASSIFIED POPULATION MEMBERS — every member of every key must carry an \
         explicit classification, and no classification means RED:\n  {}",
        unclassified.join("\n  ")
    );

    // Reach-guards are PER ROOT, never aggregate. An aggregate `files_walked`
    // floor over a population that is ~65% one root IS the engine-only boundary
    // the three-key design exists to refuse, rewritten as a number: the engine
    // root alone clears any aggregate floor with all three other roots missing,
    // and the two single-file roots contribute exactly one member each, so no
    // aggregate member floor can witness either.
    for (root, file_floor, member_floor) in [
        ("engine/src", 400usize, 15usize),
        ("phase-ai/src", 100, 5),
        ("manabrew-compat/src", 1, 1),
        ("phase-llm/src", 5, 1),
    ] {
        let (files, found) = census.per_root[root];
        assert!(
            files >= file_floor,
            "reach-guard: root {root} contributed {files} files (< {file_floor}) — the walk \
             stopped reaching it. A zero here is an instrument that never fired, not a clean tree."
        );
        assert!(
            found >= member_floor,
            "reach-guard: root {root} contributed {found} reader-key members (< {member_floor}) \
             — the key stopped seeing this crate."
        );
    }
}

/// Item 1: each `EXEMPT_DEFINING_MODULE` body holds exactly its declared count
/// of field-token occurrences. The classification arm admits any occurrence
/// inside an exempt body by NAME, so without this a second field-token occurrence
/// slipped into an exempt body would be admitted silently.
#[test]
fn exempt_defining_module_bodies_hold_their_declared_occurrence_count() {
    let src = std::fs::read_to_string(defining_module_file()).expect("read declaring file");
    let mismatches = exempt_occurrence_mismatches(&src, EXEMPT_DEFINING_MODULE);
    assert!(
        mismatches.is_empty(),
        "EXEMPT BODY OCCURRENCE DRIFT — an exempt body is admitted by name, so its \
         field-token count is declared and asserted:\n  {}",
        mismatches
            .iter()
            .map(|m| format!(
                "`{}` — {} field-token occurrences observed, {} declared",
                m.site, m.observed, m.declared
            ))
            .collect::<Vec<_>>()
            .join("\n  ")
    );
}

/// A tag with no member in its window reds as an ORPHAN — M2's mirror, which the
/// charter does not require. Without it, deleting a site while leaving its tag
/// would silently shrink the population.
///
/// ONE STATED EXCEPTION: a line reached through an `alias` tag's required
/// use-line list IS a member by that list, so a use arm tagged under an alias is
/// not an orphan even though its own line names no reader spelling.
///
/// The licensing is machine-checkable **and BOUNDED BY LEXICAL SCOPE, not by
/// FILE ORDER** — a distinction this doc previously asserted while the
/// implementation did the latter. The alias tag declares `uses: <N>`; the `WRITE`
/// dispositions declared inside the alias tag itself account for some of them;
/// and the remainder are licensed from the `CTRL read <term>` tags that follow it
/// **inside its enclosing `fn` body** (`enclosing_fn_body_end`), stopping at the
/// next alias tag. An alias tag at module scope licenses NOTHING.
///
/// Why the bound rather than a count of following tags: a file-order window
/// licenses "the next `N` tags wherever they are", so deleting a tagged use arm
/// — or two of three — slides the window onto UNRELATED tags further down a
/// 7700-line file, suppressing a genuine orphan while this arm reports green.
/// That is the precise failure this arm exists to prevent, so it must not be the
/// failure its own exception introduces.
#[test]
fn no_tag_is_an_orphan() {
    let census = walk_census();
    // ALIAS LICENSING, the one stated exception. The rule itself lives in
    // `alias_licensed_lines` at module scope, which is what makes it PLANTABLE —
    // the live tree is compliant, so a repo-scanning assertion for the bound is
    // vacuous and only planted input separates it from the file-order rule. Those
    // licensed tags are members BY THE ALIAS'S LIST: without this, D4c's use-line
    // requirement and this arm would contradict each other at exactly the three
    // arms D8 adjudicates.
    let mut licensed: BTreeSet<(String, usize)> = BTreeSet::new();
    for (prefix, root) in reader_roots() {
        for path in rs_files(&root) {
            let src =
                std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
            let rel = format!(
                "{prefix}/{}",
                path.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            );
            for line in alias_licensed_lines(&src) {
                licensed.insert((rel.clone(), line));
            }
        }
    }

    let mut orphans = Vec::new();
    for (rel, tag) in &census.orphans {
        if tag.text.contains("CTRL read alias") {
            continue; // an alias tag's own member is its binding line
        }
        if licensed.contains(&(rel.clone(), tag.end_line)) {
            continue; // a member BY AN ALIAS'S USE-LINE LIST
        }
        orphans.push(format!(
            "{rel}:{} — tag with no member in its window: {}",
            tag.end_line,
            {
                let t = tag.text.trim();
                t.chars().take(90).collect::<String>()
            }
        ));
    }
    assert!(
        orphans.is_empty(),
        "ORPHAN TAGS — a classification whose site has gone is a silently shrinking \
         population:\n  {}",
        orphans.join("\n  ")
    );
}

/// Every `alias` tag STATES a use count this census can cross-check, and every
/// enumerated use has exactly one admissible disposition.
///
/// **THE EXHAUSTIVENESS HALF IS NOT MECHANISED HERE, and this arm's own name for
/// itself used to claim it was.** Whether `uses: N` is exhaustive over the
/// BINDING's scope requires knowing which lines use the binding, which is
/// name-resolution information a source census does not have. What limb (i)
/// checks is the half that IS mechanical, and it is a real check rather than the
/// `contains("uses:")` presence test it replaces: `N` **PARSES**, and `N` is not
/// GREATER than the dispositions visible in the alias's enclosing `fn` body
/// (inline `WRITE` dispositions plus following `CTRL read <term>` tags). That is
/// the same bound `no_tag_is_an_orphan` licenses against, which is why the
/// over-declared direction is the one that matters: an inflated `N` is exactly
/// what would widen that licence window. The UNDER-declared direction is NOT
/// detected, and is declared as a fail-open residual in this module's header.
///
/// Limb (i) deliberately does NOT require the tag TEXT to name the accessor. A
/// classified member is a reader-key occupancy, so the line an alias tag
/// classifies names an accessor BY CONSTRUCTION — the window mechanism carries
/// that half — and two of the three live alias tags state the propagation in
/// prose instead of re-spelling the accessor. A text requirement there would be
/// a false red on correct sites.
///
/// DEVIATION FROM THE REVIEW'S PRESCRIBED CHANGE, recorded rather than silent:
/// the finding asks for `N` to be "cross-check[ed] against the dispositions the
/// arm can see". The cross-check implemented is an INEQUALITY (`declared >
/// visible` reds) and not an equality, because equality is a FALSE RED at a real
/// site. MEASURED at this base: the `layers.rs` alias tag declares `uses: 1`
/// with ONE inline `WRITE` disposition, and its enclosing body also carries an
/// unrelated `CTRL read 6` tag — so `visible` is 2 against a correct `declared`
/// of 1. Equality would red it, and the repair would be to inflate the
/// declaration, which is the opposite of what the finding wants. The inequality
/// catches the direction that actually does damage — an inflated `N` widening
/// `no_tag_is_an_orphan`'s licence window — and the UNDER-declared direction is
/// declared as a fail-open residual in this module's header rather than left
/// implied.
///
/// Limb (ii): each use is either a reader-key member carrying a term, or a WRITE
/// — which takes NO term by preamble (i) and is discharged by naming the
/// construct that makes the write absence-faithful together with what absence
/// does to it, drawn from the CLOSED THREE: `drop`, `skip`, `propagate`.
///
/// **No admitting key is named at a write-use line, and naming one reds.** A
/// write that is a member of no key has no key to name, and asserting the writer
/// key's single classification would be a FALSE STATEMENT ABOUT CR 901.10b.
#[test]
fn every_alias_tag_enumerates_and_disposes_of_its_uses() {
    let mut failures = Vec::new();
    for (prefix, root) in reader_roots() {
        for path in rs_files(&root) {
            let src =
                std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
            let rel = format!(
                "{prefix}/{}",
                path.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            );
            for alias in alias_enumerations(&src) {
                let AliasEnumeration {
                    end_line,
                    text: t,
                    declared,
                    inline_writes,
                    in_scope_reads,
                    scope_end,
                } = alias;
                // LIMB (i), now a PARSE and a CROSS-CHECK rather than a presence
                // test. `contains("uses:")` never read `N`, never compared it to
                // anything, and read as an enumeration check while being a
                // presence check — the exact shape this census refuses elsewhere.
                let Some(declared) = declared else {
                    failures.push(format!(
                        "{rel}:{end_line} — `alias` tag declares no PARSEABLE `uses: <N>`; limb \
                         (i) requires the enumeration to be stated as a number this census can \
                         cross-check, not merely to mention the token."
                    ));
                    continue;
                };
                let visible = inline_writes + in_scope_reads.len();
                if declared > visible {
                    failures.push(format!(
                        "{rel}:{end_line} — `alias` tag declares `uses: {declared}` but only \
                         {visible} disposition(s) are VISIBLE in its scope ({inline_writes} \
                         inline WRITE disposition(s) + {} `CTRL read <term>` tag(s) before the \
                         enclosing body's close at {}). An OVER-declared enumeration is what \
                         widens `no_tag_is_an_orphan`'s licence window, so it reds here. (The \
                         UNDER-declared direction is a declared fail-open residual — see this \
                         module's header — because it needs name resolution a source census \
                         does not have.)",
                        in_scope_reads.len(),
                        scope_end.map_or_else(
                            || "<no enclosing fn body>".to_string(),
                            |l| format!("line {l}")
                        ),
                    ));
                }
                // Closed three-behaviour enumeration at every declared WRITE use,
                // through the module-scope verdict the planted legs exercise, so
                // the arm and its plants cannot disagree about the rule.
                for defect in write_use_defects(&t) {
                    match defect {
                        WriteUseDefect::NamesNoClosedBehaviour => failures.push(format!(
                            "{rel}:{end_line} — an enumerated WRITE use names no absence \
                             behaviour from the CLOSED THREE (drop / skip / propagate). The \
                             three-behaviour enumeration is the OPERATIVE TEST and the spelling \
                             list is illustrative, so a fresh spelling reds on arrival."
                        )),
                        WriteUseDefect::NamesAdmittingKey => failures.push(format!(
                            "{rel}:{end_line} — an enumerated WRITE use names an ADMITTING KEY. \
                             Limb (ii) requires none and permits none: a write of a seat that is \
                             not the by-default controller field is a member of no key, and \
                             tagging it `kind-warranted-write` would be a false statement about \
                             CR 901.10b."
                        )),
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "ALIAS / WRITE-USE DEFECTS:\n  {}",
        failures.join("\n  ")
    );
}

/// Skip the comment-continuation marker `tags_in_source` ITSELF deposits.
///
/// A whole-line comment run is joined with `comment_half(l).trim()`, so every
/// interior line boundary puts a literal `// ` in the MIDDLE of the tag text. A
/// declaration that wrapped between its anchor and its word therefore reads
/// `shape // \`keyed(x)\``, and MEASURED at this base two of the three real
/// `keyed` tags wrap exactly there. Skipping the marker normalises the JOINER'S
/// OWN ARTIFACT; it does not widen what counts as a declaration, because the
/// full-identifier-width rule still applies to whatever follows. The alternative
/// is a convention whose verdict depends on where a comment happened to wrap —
/// invisible to the author and not controlled by `rustfmt`.
///
/// **THE DECLARED HOSTILE SHAPE, STATED AT THE CODE'S ACTUAL REACH AND NOT
/// NARROWER.** The loop strips markers **repeatedly**, and `tags_in_source`
/// joins with `" "` over `comment_half(l).trim()`, so a `//`-only line
/// contributes a bare `//` to the joined text. The admitted shape is therefore
/// an anchor separated from its word by **any number of `//`-only lines**, not
/// merely by one wrap — e.g. a tag reading
/// `… not a closure shape` / `//` / `` `local` would be wrong … `` resolves to
/// `Some("`local`")` while declaring nothing. A residual that said "immediately
/// followed" would be narrower than the code and would declare less than the
/// function admits — which is the defect shape this wording defends against, a
/// declaration written from the intent rather than from the reach.
/// MEASURED at this base: **0** instances in the
/// tree. Bounding the strip to a single marker was considered and refused — it
/// would reintroduce exactly the wrap-sensitivity this skip exists to remove,
/// trading a declared fail-open for an undeclared false red. Direction:
/// **fail-OPEN**, declared rather than repaired.
fn skip_comment_continuation(s: &str) -> &str {
    let mut s = s.trim_start();
    while let Some(rest) = s.strip_prefix("//") {
        s = rest.trim_start();
    }
    s
}

/// THE CANONICAL DECLARATION ANCHOR of a member of the closed four.
///
/// **THE FOUR DO NOT SHARE ONE ANCHOR, AND THE ASYMMETRY IS THE STRUCTURE**, not
/// an inconsistency to tidy away. Term 6's disposition set is closed at four: the
/// three SHAPES (`terminal`, `keyed`, `local`) plus the `delegated`
/// PRECONDITION, which is NOT a fourth shape. A shape declares itself after
/// `shape `; the precondition declares itself after `CLOSURE: `, by naming its
/// one inner authority in parens. Spelling `delegated` after `shape ` would
/// promote it to a fourth shape, so that spelling is REFUSED here by
/// construction — which is the same load-bearing absence `SHAPES` holds in its
/// own list, now mechanical on the parenthesised spelling too rather than only
/// on the bare one.
fn declaration_anchor(shape: &str) -> &'static str {
    match shape {
        "delegated" => "CLOSURE: ",
        _ => "shape ",
    }
}

/// Does a term-6 tag's NAMED destination/authority join the reader key?
///
/// THE TWO LIMBS ARE DELIBERATELY ONE FUNCTION, because their strictness has to
/// be identical and a reader must be able to see that it is. `keyed(X)` requires
/// **X** — the destination's own name — to appear in `READER_NEEDLES`;
/// `delegated(X)` requires **X** — the one inner authority — to appear there.
/// Neither is admitted by a per-site exception list, and there is none.
///
/// **BOTH LIMBS ARE KEYED ON DECLARATION POSITION, AND THIS SENTENCE GOVERNS THE
/// WHOLE FUNCTION.** The parenthesised spelling must begin at that shape's own
/// [`declaration_anchor`] — `shape ` for `keyed`, `CLOSURE: ` for `delegated` —
/// across an optional backtick and across the joiner's `// ` marker. A BARE
/// MENTION ELSEWHERE IN THE TAG DECLARES NOTHING: a term-6 tag is entitled to
/// EXPLAIN ITSELF by naming the limb it does not take, and the real `delegated`
/// site does exactly that ("`keyed` would NOT hold: it requires the
/// destination's own name to JOIN the reader key"). Until this was keyed on
/// position the limbs admitted a `keyed(x)`/`delegated(x)` ANYWHERE in the joined
/// run, so a tag could satisfy a limb out of prose that declared nothing — the
/// same class of fail-open `declared_closure_shape` was tightened to refuse, left
/// standing in the two limbs whose own doc claimed position-keying. Its paired
/// negatives are legs (vi) and (vii) of the term-6 family in
/// `planted_inputs_discriminate_every_arm`.
///
/// EVERY anchor occurrence is tried, for the same reason
/// `declared_closure_shape` tries every `shape `: a merged run can carry more
/// than one declaration, and stopping at the first would make a correct second
/// one invisible.
///
/// Returns `Err(reason)` when the tag declares the shape but its named target is
/// absent from the key, `Ok(false)` when the tag does not declare that shape at
/// all, `Ok(true)` when it declares it and the target is in the key.
fn named_target_joins_reader_key(tag: &str, shape: &str) -> Result<bool, String> {
    let anchor = declaration_anchor(shape);
    let open = format!("{shape}(");
    let mut declared: Option<&str> = None;
    let mut from = 0usize;
    while let Some(rel) = tag[from..].find(anchor) {
        let at = from + rel + anchor.len();
        from = at;
        let decl = skip_comment_continuation(&tag[at..]);
        let decl = decl.strip_prefix('`').unwrap_or(decl);
        if let Some(rest) = decl.strip_prefix(open.as_str()) {
            declared = Some(rest);
            break;
        }
        // The shape word AT DECLARATION POSITION but with no parenthesised
        // target: uncheckable, so it reds here rather than falling through to
        // the bare-word arm of the closed-four list. Width-guarded, so
        // `keyed_thing(..)` is not a `keyed` declaration.
        if let Some(rest) = decl.strip_prefix(shape) {
            if !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
                return Err(format!("`{shape}` naming no target"));
            }
        }
    }
    let Some(rest) = declared else {
        // Declaring the shape and naming NO target reds rather than falling
        // through as "shape not declared": the whole content of these two limbs
        // is the NAME, so an unnamed `keyed`/`delegated` claim is uncheckable and
        // must not be admitted by the bare-word arm of the closed-four list.
        // THIS BRANCH'S OWN SUBJECT is only that Err-vs-`Ok(false)`
        // discrimination; the declaration-position rule it used to assert is
        // stated in the rustdoc above, where it governs the whole function.
        return if tag.contains(&format!("shape `{shape}`")) {
            Err(format!("`{shape}` naming no target"))
        } else {
            Ok(false)
        };
    };
    let named: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if named.is_empty() {
        return Err(format!("`{shape}` naming no target"));
    }
    // FULL-IDENTIFIER-WIDTH membership, and the width is the whole point. A
    // SUBSTRING test admits a name that is a proper substring of a needle but
    // names no reader at all: `controller` is a substring of
    // `.by_default_controller(` and of three more needles, so
    // `` shape `keyed(controller)` `` passed while naming nothing — an admission
    // by substring, which is exactly the per-site looseness these two limbs
    // refuse by construction, inside a check whose own stated claim is mechanical
    // strictness. The needles carry decorations (a trailing `(`, some a leading
    // `.`), so they are stripped with `strip_prefix`/`strip_suffix` and compared
    // whole rather than by building a string to match against. Its paired
    // negative is leg 5 of the term-6 family in
    // `planted_inputs_discriminate_every_arm`; a narrowing with no test for what
    // it newly refuses is an untested narrowing.
    if READER_NEEDLES.iter().any(|n| {
        let bare = n.strip_prefix('.').unwrap_or(n);
        let bare = bare.strip_suffix('(').unwrap_or(bare);
        bare == named
    }) {
        Ok(true)
    } else {
        Err(format!(
            "`{shape}({named})` names a target that is NOT in READER_NEEDLES, so its \
             consumers are not population members and the closure discharges nothing. \
             This limb is exactly as strict as the other's, and a per-site exception list \
             is not an admissible way to admit the site."
        ))
    }
}

/// THE THREE CLOSURE SHAPES, each in its BARE and its BACKTICKED spelling —
/// **three shapes, six entries**, and the two spellings are not two shapes.
///
/// **`delegated` IS ABSENT FROM THIS LIST IN BOTH SPELLINGS AND ITS ABSENCE IS
/// LOAD-BEARING.** The closed-FOUR set is these three shapes plus the
/// `delegated` PRECONDITION, which is *not* a fourth shape: a `delegated` claim
/// is admissible only through `named_target_joins_reader_key`, which requires its
/// named inner authority to join the reader key. Adding `delegated` here would
/// admit a tag reading `shape delegated` with no parens and no other shape word
/// on the bare-word arm — a `delegated` claim with nothing checkable in it, which
/// is the one thing this list exists to refuse.
///
/// AT MODULE SCOPE, and that is a REQUIREMENT rather than tidiness: while this
/// list and its predicate were function-local, `planted_inputs_discriminate_every_arm`
/// could not reach them at all, so the limb below was the one leg of the term-6
/// family with no planted input.
const SHAPES: &[&str] = &[
    "terminal",
    "`terminal`",
    "keyed",
    "`keyed`",
    "local",
    "`local`",
];

/// Which closed-set shape does this tag DECLARE, **at DECLARATION POSITION**?
///
/// Keyed on the word immediately after `shape ` — the same declaration-position
/// rule `named_target_joins_reader_key` applies to its two limbs, across the same
/// [`skip_comment_continuation`] normalisation — so ONE notion of "what shape
/// does this tag declare" decides all four members of the closed set rather than
/// two strict limbs and one loose one.
///
/// It replaces a bare `t.contains(s)` over the whole joined tag text, which was a
/// fail-open of the exact class the sibling limbs were tightened to refuse: the
/// bare words are substrings of `keyed(`, `re-keyed`, `value-keyed`,
/// `line-keyed`, `token-keyed`, `locally`, `location` and `terminally`, every one
/// of which occurs in this run's own prose register. A tag reading
/// "→ a locally scoped `Option<PlayerId>`" declared NO closure shape and yet
/// satisfied a limb whose failure message asserts that the set is closed at four
/// — a claim of mechanical strictness over a substring test, which is the one
/// defect this census cannot afford in its own arms.
///
/// Two further properties, each deliberate:
///
/// 1. **FULL IDENTIFIER WIDTH.** The character after the match must not continue
///    the identifier, so `locally` does not satisfy `local`. This is the same
///    width rule, for the same reason, as the `READER_NEEDLES` membership test in
///    `named_target_joins_reader_key`.
/// 2. **EVERY `shape ` OCCURRENCE IS TRIED, not just the first.**
///    `tags_in_source` merges a maximal whole-line comment run into ONE tag, and
///    such a run can carry more than one declaration; stopping at the first
///    occurrence would make a correct second declaration invisible.
/// 3. **THE JOINER'S `// ` MARKER IS SKIPPED** via
///    [`skip_comment_continuation`], so a declaration that wrapped between
///    `shape ` and its word still counts. Without it the rule's verdict depends
///    on where the comment wrapped: MEASURED at this base, the three real `local`
///    tags satisfy the un-normalised rule only because their runs wrap BEFORE
///    `shape`, while two of the three `keyed` tags wrap AFTER it — so the
///    un-normalised rule was one re-wrap away from false-redding a canonically
///    spelled tag.
///
/// DEVIATION FROM THE REVIEW'S PRESCRIBED CHANGE, recorded rather than silent:
/// the finding asks for this limb to be keyed on declaration position "using the
/// same extraction `named_target_joins_reader_key` already performs, so ONE
/// PREDICATE decides what shape a tag declares". The RULE is now one rule —
/// declaration position, full identifier width, continuation-normalised — and the
/// two functions now SHARE its two mechanical halves
/// ([`skip_comment_continuation`] and [`declaration_anchor`]) rather than only
/// agreeing in prose. It is still spelled in a second function rather than folded
/// into that one, because the two EXTRACT DIFFERENT THINGS:
/// `named_target_joins_reader_key` extracts a *named target* and must then test
/// it for `READER_NEEDLES` membership, which has no meaning for the three
/// target-less bare words `SHAPES` must keep admitting — three shapes in six
/// entries. Folding them into a `Result<bool, String>` keyed on a named target
/// would mean either dropping the bare spellings or giving that function a
/// second, target-less mode, and a predicate with two modes is how the loose
/// copy survived the last time this arm was tightened. So: one rule, two
/// extractions, the shared halves in shared code — and the remaining parity
/// asserted by planted legs.
fn declared_closure_shape(tag: &str) -> Option<&'static str> {
    let mut from = 0usize;
    while let Some(rel) = tag[from..].find("shape ") {
        let at = from + rel + "shape ".len();
        from = at;
        let decl = skip_comment_continuation(&tag[at..]);
        for s in SHAPES {
            let Some(rest) = decl.strip_prefix(*s) else {
                continue;
            };
            if !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
                return Some(*s);
            }
        }
    }
    None
}

/// A term-6 site's closure obligation holds in one of a set CLOSED AT FOUR: the
/// three shapes (`terminal`, `keyed`, `local`) plus **`delegated`, naming its one
/// inner authority**.
///
/// This arm is a DISJUNCTION WITH A PARALLEL, EQUALLY STRICT LIMB, and that is
/// the point: `keyed` requires the destination's OWN name to appear in
/// `READER_NEEDLES`, and `delegated(X)` requires **X** to appear there. So a
/// delegating wrapper passes because its named inner authority is genuinely
/// keyed — the consumers of that authority are population members carrying
/// terms — and NOT because a wrapper was waved through. A HAND-WRITTEN PER-SITE
/// EXCEPTION LIST IS NOT AN ADMISSIBLE WAY TO ADMIT A `delegated` SITE, so there
/// is none: the limb is mechanical, and a `delegated` tag naming an authority
/// that is not in the key REDS.
///
/// A `delegated` tag must also name **the subject class the `None` is indexed
/// to**, because that is what makes its meaning obligation checkable: where that
/// subject class leaves the governed field's class, the narrower "absent
/// by-default controller" sentence claims more than the site provides.
#[test]
fn every_term_6_closure_shape_is_one_of_the_closed_four() {
    let mut failures = Vec::new();
    for (prefix, root) in reader_roots() {
        for path in rs_files(&root) {
            let src =
                std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
            let rel = format!(
                "{prefix}/{}",
                path.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            );
            for tag in tags_in_source(&src) {
                let t = &tag.text;
                if !t.contains("CTRL read 6 ") {
                    continue;
                }
                let mut declared = false;
                // THE TWO LIMBS, now genuinely parallel: each checks the name ITS
                // OWN shape spells. The `keyed` limb was missing from an earlier
                // draft of this arm while its failure message already claimed
                // parity with it — a fail-open that leg (f)(ii) exists to catch,
                // asserted by a test that did not test it.
                for shape in ["keyed", "delegated"] {
                    match named_target_joins_reader_key(t, shape) {
                        Ok(true) => declared = true,
                        Ok(false) => {}
                        Err(why) => {
                            declared = true;
                            failures.push(format!("{rel}:{} — {why}", tag.end_line));
                        }
                    }
                }
                if t.contains("delegated(") && !t.contains("indexed to") {
                    failures.push(format!(
                        "{rel}:{} — `delegated` tag not naming THE SUBJECT CLASS THE `None` \
                         IS INDEXED TO, which is what makes its meaning obligation checkable.",
                        tag.end_line
                    ));
                }
                // THE THIRD LIMB, at the SAME strictness as its two siblings:
                // keyed on DECLARATION POSITION (the word immediately after
                // `shape `) and at full identifier width, so a shape word that
                // occurs only in PROSE declares nothing. It was a bare substring
                // test over the whole joined tag while this arm's failure message
                // already asserted that the set is closed at four — the same
                // shape of fail-open that leg (f)(ii) exists to catch, and the
                // one this arm's own comment above says it was written to fix.
                // ALL THREE LIMBS ARE NOW POSITION-KEYED: the two above were
                // position-INSENSITIVE while their own doc claimed otherwise, so
                // a `keyed(x)`/`delegated(x)` anywhere in the joined run
                // satisfied them.
                if !declared && declared_closure_shape(t).is_none() {
                    failures.push(format!(
                        "{rel}:{} — term-6 tag declaring NO disposition AT DECLARATION \
                         POSITION. The set is closed at four, and THE FOUR DO NOT SHARE ONE \
                         ANCHOR: the three SHAPES (terminal, keyed, local) must follow \
                         `shape `, bare or backticked, at full identifier width; the \
                         `delegated(<inner authority>)` PRECONDITION must follow `CLOSURE: ` \
                         and is NOT a shape, so spelling it after `shape ` is refused — that \
                         spelling would make it a fourth shape. Either anchor may be \
                         separated from its word by the joiner's `// ` marker. A shape word \
                         appearing only in prose (`locally`, `value-keyed`, `terminally`, or a \
                         bare mention elsewhere in the tag) declares nothing.",
                        tag.end_line
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "TERM-6 CLOSURE-SHAPE DEFECTS:\n  {}",
        failures.join("\n  ")
    );
}

// ---- the no-totaling decision, at MODULE scope so the planted arm can
// exercise the SAME predicate the real arm uses ----

/// Unconditional totalings.
const FORBIDDEN: &[&str] = &[".unwrap_or(", ".unwrap_or_default(", ".unwrap_or_else("];

/// `map_or` / `map_or_else` are forbidden ONLY when the map arm is the
/// IDENTITY (`|c| c`) — a totaling spelled to evade the bullets above. A
/// NON-identity map arm is the admissible spelling the widened live
/// authorities use. MEASURED: clippy rejects the identity
/// `Option::map_or_else` and `Result::map_or_else` forms but does NOT lint
/// `Option::map_or(seat, |c| c)` or `Result::map_or(seat, |c| c)` at all, so
/// clippy closes two of the four identity spellings and this arm closes all
/// four independently of the toolchain.
fn has_identity_map_arm(half: &str) -> bool {
    for key in [".map_or(", ".map_or_else("] {
        let mut from = 0usize;
        while let Some(rel) = half[from..].find(key) {
            let at = from + rel;
            from = at + 1;
            let rest = &half[at..];
            let mut scan = 0usize;
            while let Some(bar) = rest[scan..].find('|') {
                let open = scan + bar + 1;
                let Some(close_rel) = rest[open..].find('|') else {
                    break;
                };
                let close = open + close_rel;
                let param = rest[open..close].trim();
                if !param.is_empty() && param.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    let body = rest[close + 1..].trim_start();
                    let ident: String = body
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect();
                    if ident == param {
                        let after = body[ident.len()..].trim_start();
                        if after.starts_with(')') || after.starts_with(',') {
                            return true;
                        }
                    }
                }
                scan = close + 1;
            }
        }
    }
    false
}

/// Which term-5 warrant licenses an assertion at this site, if any. `None` is an
/// unlicensed site, and `None`-vs-`Some` expresses "unlicensed" as the ABSENCE of
/// a warrant rather than as a false flag — the same shape this vocabulary uses
/// everywhere else.
///
/// **A TYPED PAIR RATHER THAN A `bool`, and the reason is substantive rather than
/// stylistic.** The licensing axis is already a closed two-member vocabulary in
/// the tag grammar (`5-K` / `5-P`), so this mints no new distinction. The two
/// members are **not interchangeable downstream**: a `5-P` warrant carries a
/// parent-charter **3c** re-adjudication obligation and a `FIVE_P_ROSTER`
/// membership requirement that a `5-K` warrant does not, so a predicate that will
/// need the kind is written against a type that can carry it. A `bool` destined
/// to grow a third state is the exact case CLAUDE.md's "never a raw `bool`" rule
/// exists for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Term5Warrant {
    /// `5-K` — a guarding construct provably excludes the controllerless kind
    /// before the read, on every inbound path.
    KindWarrant,
    /// `5-P` — the phase order alone, with no construct available. Carries the
    /// `FIVE_P_ROSTER` membership requirement and 3c's re-adjudication duty.
    PhaseOrdering,
}

/// The warrant a site's tag names, if any — the one place the tag alphabet is
/// mapped onto the type, so the real arm and every planted leg agree on it.
///
/// **TAKES ONE HEAD, NOT A MERGED RUN.** Callers pass a single head segment —
/// [`Tag::nearest_head`] when the subject is a member line, [`Tag::heads`] when
/// the subject is the tag grammar. A `contains` over a run's joined text
/// licenses a member from a head that is not its own, which is the merge hazard
/// [`declared_closure_shape`] handles explicitly and this predicate used to
/// inherit unhandled. See [`Tag::heads`] for the measurement that makes it
/// latent and for why the two accessors are not interchangeable.
///
/// **THE `5-K`-WINS ORDERING IS NOW REACHABLE FROM THE REAL ARM AND IS
/// DECLARED.** The term-5 grammar arm used to derive `is_k` and `is_p` as
/// INDEPENDENT booleans inline, so a head naming BOTH kinds ran both blocks;
/// routed through this mapping, `5-K` wins and the `5-P` obligations are not
/// checked. MEASURED at this base: **zero** heads name both kinds (28 `read 5`
/// heads, 27 `5-K` and 1 `5-P`), so the two readings agree here. A head naming
/// both would be a malformed tag under term 5's own "they are NOT
/// interchangeable" sentence, and the admissible repair is to red it rather than
/// to restore the independent booleans — deferred, because adding that red is a
/// grammar extension and this is the round that makes the mapping single.
fn tag_warrant(tag_text: &str) -> Option<Term5Warrant> {
    if tag_text.contains("CTRL read 5-K") {
        Some(Term5Warrant::KindWarrant)
    } else if tag_text.contains("CTRL read 5-P") {
        Some(Term5Warrant::PhaseOrdering)
    } else {
        None
    }
}

/// What ONE term-5 head's own segment fails to carry — the closed set of defect
/// shapes the term-5 grammar admits.
///
/// A typed set rather than rendered strings, for the reason the vocabulary gives
/// everywhere else: the arm's failure messages are prose a plant cannot assert
/// on without pinning that prose, while the SHAPES are what the grammar closes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Term5Defect {
    /// A term-5 tag naming NEITHER warrant kind.
    NoWarrantKind,
    /// A `5-K` tag naming no guarding construct.
    KindNamesNoConstruct,
    /// A `5-K` tag carrying no `Admitted kind set: {…}` segment.
    KindNamesNoAdmittedKinds,
    /// A `5-P` tag whose site `FIVE_P_ROSTER` does not carry.
    PhaseOrderingUndeclared,
    /// A `5-P` tag not stating the no-push-until-3c precondition.
    PhaseOrderingOmits3c,
}

/// The term-5 defects ONE head's own segment carries.
///
/// AT MODULE SCOPE so the planted arm exercises the SAME verdict the real arm
/// uses — this file's standing requirement, and it was UNMET here while this
/// verdict lived in the arm body: the four term-5 plants asserted `contains`
/// properties of strings the test had just built, which witnesses the fixture
/// and not the predicate. (That is the root cause of the declared
/// fixture-string residual, not a second defect beside it.)
///
/// `is_k`/`is_p` are NOT re-derived here. The mapping from the tag alphabet onto
/// [`Term5Warrant`] is [`tag_warrant`]'s and only [`tag_warrant`]'s, which is
/// what makes that function's own claim to be "the one place the tag alphabet is
/// mapped onto the type, so the real arm and every planted leg agree on it" true
/// of the real arm as well as of the plants.
fn term_5_head_defects(head: &str, site_id: &str, roster: &BTreeSet<&str>) -> Vec<Term5Defect> {
    if !head.contains("CTRL read 5") {
        return Vec::new();
    }
    let Some(warrant) = tag_warrant(head) else {
        // The bare `5` stays in the alphabet DELIBERATELY, so that a tag naming
        // term 5 without a warrant kind is RECOGNISED as a term-5 tag and reds
        // with that message rather than as a malformed tag.
        return vec![Term5Defect::NoWarrantKind];
    };
    let mut out = Vec::new();
    match warrant {
        Term5Warrant::KindWarrant => {
            if !head.contains("warrant:") {
                out.push(Term5Defect::KindNamesNoConstruct);
            }
            if !head.contains("Admitted kind set: {") {
                out.push(Term5Defect::KindNamesNoAdmittedKinds);
            }
        }
        Term5Warrant::PhaseOrdering => {
            if !roster.contains(site_id) {
                out.push(Term5Defect::PhaseOrderingUndeclared);
            }
            if !head.contains("3c") {
                out.push(Term5Defect::PhaseOrderingOmits3c);
            }
        }
    }
    out
}

/// Every term-5 defect a whole TAG carries, head by head against each head's own
/// segment — the real arm's per-tag verdict, so a plant can exercise the
/// composition and not only the leaf.
fn term_5_tag_defects(tag: &Tag, site_id: &str, roster: &BTreeSet<&str>) -> Vec<Term5Defect> {
    tag.heads()
        .flat_map(|head| term_5_head_defects(head, site_id, roster))
        .collect()
}

/// Why the no-totaling scan could NOT see where a reader's chained expression
/// ends — the two shapes in which [`reader_chained_tail`] reports an INCOMPLETE
/// window instead of returning a short one silently.
///
/// **THIS TYPE IS WHAT CLOSED THIS MODULE'S ONE *UNDECLARED-AND-UNOWNED*
/// FAIL-OPEN, AND THE CLOSURE IS A CHANGE OF DIRECTION RATHER THAN A CHANGE OF
/// REACH.**
///
/// **ONE VOCABULARY, USED THE SAME WAY IN BOTH PLACES IT APPEARS HERE, because
/// an earlier draft used two.** *Unowned* means exactly one thing: **no phase's
/// arrival closes it.** It is a statement about CLOSURE and says nothing about
/// whether the hole is written down. *Declared* is the independent property: the
/// hole is named in the file, with its direction and its reachability, so a
/// later reader can adjudicate it. The two combine, and the bad state is the
/// conjunction:
/// * the hole this type replaced was **UNDECLARED AND UNOWNED** — nothing in the
///   file said it existed and no phase closed it. That conjunction is the worst
///   of the available states for a hole in a structural instrument, and it is
///   what "ONE" counts. The header's other fail-opens are each declared AND
///   owned.
/// * the FOURTH "cannot see" bullet below is **DECLARED AND UNOWNED** — no
///   phase's arrival closes it either, and the ATTRIBUTION paragraph says so in
///   terms, but it is named with its direction and its reachability and its
///   repair, so it is adjudicable. **An earlier draft of that paragraph argued
///   from "no later phase's scope has to grow", which is a DIFFERENT PREDICATE
///   from "some phase closes it"** and does not reach the conclusion it was used
///   for.
///
/// So "ONE" is a count of the *undeclared* fail-opens this module had, and the
/// fourth bullet does not falsify it. It is **not** a claim that this scan has no
/// other fail-open — that bullet is one. The scan used to
/// stop after a fixed line budget (`CHAIN_LOOKAHEAD_LINES`, 6) and return the
/// truncated tail with **no signal at all**: a `FORBIDDEN` totaling appended
/// past the budget was not scanned, no arm asserted anything about the
/// truncation, and the arm stayed GREEN. Since this phase's acceptance is
/// STRUCTURAL rather than behavioural, a hole in the instrument was a hole in
/// the acceptance, and the hazard it left open was the one the widening phase
/// creates: a `.unwrap_or(…)` appended at a chain's tail would total an absent
/// controller into a seat with this arm — the prohibition's only standing
/// enforcement — reporting nothing.
///
/// **THE REPAIR, STATED AS A RULE RATHER THAN AS A CARDINALITY**, because every
/// per-site figure here moves the moment a reader site is added or a chain is
/// respelled, and a stale figure in the file that enforces the grammar is the
/// defect this module keeps re-finding. The rule:
///
/// 1. The scan runs to the chain's own boundary, found by [`expression_end`]'s
///    depth walk — **never to a line count**.
/// 2. The walk is bounded by the ENCLOSING `fn` BODY'S CLOSING LINE
///    ([`enclosing_fn_body_end_in`]), INCLUSIVE. That bound is derived from the
///    source, not stored: there is no allowlist of coordinates, no cardinality
///    floor and no per-site declaration, so no ordinary refactor can move a
///    chain out from under it and no re-pin is ever owed. It also cannot cut a
///    genuine chain short, because an expression cannot outlive the body it is
///    written in — which is precisely the property a line budget never had.
/// 3. If the boundary is NOT found inside that bound, or no enclosing `fn` body
///    is derivable at all, the scan says so and the arm REDS. Exhaustion is no
///    longer silent: the scan can no longer hand back a short window as though
///    it were a whole one *because it ran out of room*, which is exactly the
///    fail-open this type replaced.
///
///    **THAT CLAIM IS ABOUT EXHAUSTION AND IS NOT A TOTALITY — which a
///    superseded draft of this very sentence got wrong, in the direction this
///    rustdoc's own preamble calls worse than the hole it replaced.** The draft
///    read "so this instrument now fails CLOSED in every direction: either it
///    saw the whole chain, or it reported that it did not", and that is one
///    direction too strong. It holds when [`expression_end`] finds NO boundary.
///    It does NOT hold when [`expression_end`] finds a boundary that is not one:
///    a SPURIOUS boundary is reported as COMPLETE and nothing reds. That is the
///    FOURTH bullet below, and it was absent from this type's "cannot see"
///    enumeration when the totality was written — which is how the over-claim
///    survived: the enumeration it summarised carried the same gap, so
///    summarising that enumeration faithfully still over-claimed.
///
/// **WHY THE RED IN (3) NEEDS NO PIN, WHICH IS WHAT MADE THIS REPAIR ADMISSIBLE
/// WHERE THE EARLIER ONES WERE NOT.** An arm that reds on budget exhaustion had
/// to TOLERATE the sites exhausting it on the day it landed, and tolerating
/// them needed a cardinality, an allowlist of their coordinates, or a per-site
/// declaration — all the pin shape this charter forbids, relocated onto four
/// crates. Bounding by the enclosing body removes the subject rather than
/// tolerating it: **every** site that used to exhaust the budget now finds its
/// boundary, so the tolerated set is EMPTY and the red is a plain universal
/// quantification like every other arm's. MEASURED at this base over the
/// reader-key population: the sites whose chain continues past the reader's own
/// line all find a boundary inside their enclosing body; **no** `FORBIDDEN`
/// spelling falls inside any of the resulting windows, so the widening
/// false-reds nothing here; and for every site that already found a boundary
/// inside the old budget the boundary is the SAME line, so the repair's blast
/// radius is exactly the sites the budget used to truncate. At the site the
/// fail-open was declared at — `engine/src/game/triggers.rs`'s
/// `.targeting_source_controller(source_id)` reader — the window now closes on
/// the enclosing `}` rather than six lines down, so that chain's genuine tail
/// is INSIDE it and a totaling appended there REDS.
///
/// **WHAT THE INSTRUMENT STILL CANNOT SEE, stated because a closure that
/// over-claims is worse than the fail-open it replaces.** FOUR things. The first
/// three are not the old fail-open and each runs in the closed direction; the
/// FOURTH runs **fail-OPEN** — the old one's direction in a different mechanism
/// — which is why (3) above claims exhaustion and not every direction:
///
/// * The bound inherits [`enclosing_fn_body_end`]'s brace counting, which
///   counts a `{` or `}` inside a STRING or CHARACTER literal. A literal brace
///   between the enclosing `fn` and the reader can therefore move the bound.
///   Direction: **fail-CLOSED either way, and that is the point of (3)** — too
///   LATE a bound widens the window (spurious red, this census's declared
///   direction), while too EARLY a bound no longer truncates silently, it reds
///   through [`Self::ReachedScanLimit`].
/// * A reader at MODULE scope has no enclosing `fn` body, so its chain's end is
///   not derivable at all. That reds through [`Self::NoEnclosingFnBody`] rather
///   than scanning nothing. The population is empty at this base, and a reader
///   in a `const`/`static` initializer is the shape that would join it.
/// * [`expression_end`]'s OVER-REACH is unrepaired and is a different fault
///   from the one above: it finds no boundary on a sibling `&&`/`||` operand, on
///   an arm or block body opened by a trailing `{`, or inside an `expect`
///   string, so the window at such a site is wider than the chain. Over-reach is
///   the fail-CLOSED direction — a spurious red, never a missed site — and it is
///   now bounded by the enclosing body rather than by a budget, which is why
///   widening it introduced no red here. A precision improvement, not a hole.
/// * **[`expression_end`]'s UNDER-REACH — a boundary WHERE THERE IS NONE — and
///   this is the one item here that runs the same direction as the fail-open
///   this type replaced.** `expression_end` walks raw characters, and
///   `source_census::code` removes a LEADING block comment and a TRAILING `//`
///   comment but **not** a string or character literal, so a literal's contents
///   are walked as code. A `)`/`]`/`}` quoted inside a literal consumes one
///   level of the depth counter, so the enclosing call's own real closer is the
///   character that goes depth-below-0 and is read as the enclosing group's —
///   a boundary at the end of THAT call rather than at the chain's.
///   [`chained_tail_within`] then takes its `Some(end)` arm, which returns
///   [`ChainTail::complete`]: **a TRUNCATED window reported as COMPLETE**, so a
///   `FORBIDDEN` totaling chained past that point is never scanned and this arm
///   — the prohibition's only standing enforcement — stays GREEN. Direction:
///   **fail-OPEN.**
///
///   **IT IS THE SAME LITERAL-BLINDNESS AS THE FIRST BULLET'S AND THE OPPOSITE
///   DIRECTION, WHICH IS WHY IT IS A SEPARATE ITEM AND NOT A CLAUSE OF IT.**
///   There the blindness moves the BOUND, and a bound that is wrong in either
///   direction either widens the window or reds through
///   [`Self::ReachedScanLimit`]; here it invents the BOUNDARY, and a window that
///   stops at an invented boundary reports `limit == None`. Nothing reds, so
///   nothing in (3) applies.
///
///   **REACHABILITY: LOW, and argued rather than asserted**, because a declared
///   gap with no reachability argument invites either a needless repair or false
///   comfort. The depth-0 PUNCTUATION route is closed by the grammar, not by
///   luck: in a method chain every literal sits inside some call's parens, so a
///   `,` or `;` quoted in it is at depth >= 1 and the `if *depth == 0` guard
///   skips it; reaching that route would need a literal at the chain's own base
///   depth, which a run of `.method(..)` segments does not produce. What stays
///   reachable is the BRACKET route above, and it needs a literal that quotes an
///   UNMATCHED closer — an `.expect("… )")` message is the realistic shape — on
///   a line this walk visits. Two sub-cases, and they are NOT the same case:
///   - on a CONTINUATION line, the window truncates at that call and whatever is
///     chained after it goes unscanned. This is the live hazard.
///   - on the reader's OWN line, nothing ON THAT LINE is hidden:
///     [`forbidden_totaling`] re-derives `reader_end` from `half` alone and
///     scans `half[reader_end..]` in FULL, independently of where this walk
///     stopped. **It is not therefore harmless, though** —
///     [`reader_chained_tail`] asks "does this chain continue past the reader's
///     own line?" through the deliberately empty window FIRST, and a spurious
///     boundary there answers "no", so a chain that really does continue loses
///     its whole tail. Same direction and same mechanism, one line earlier.
///
///   **NOT REPAIRED HERE, deliberately, and the repair is nameable rather than
///   open-ended: teach THIS FILE'S OWN depth walk — [`expression_end`] — to skip
///   string and character literals. That is the only admissible site, and the
///   DIRECTION is why.**
///
///   An earlier draft of this sentence recommended `source_census::code`'s level
///   FIRST, "so every census that scans a region inherits it", with
///   `expression_end` as a conditional afterthought. **That points the repair in
///   the fail-OPEN direction and must not be followed.** `code_span`'s own
///   rustdoc GUARANTEES the opposite direction for exactly this input:
///   *"Whatever survives both guards — a `//` after a quote, a `/* … */` opened
///   mid-line, a string literal quoting the defect, or the interior lines of a
///   multi-line block comment — is still scanned, and would ADD a hit. That
///   direction is fail-CLOSED: spurious red, never a missed site."* Teaching
///   `code` to strip literals would REMOVE text that is currently scanned, which
///   is under-counting — and the same rustdoc calls under-counting *"the one
///   direction a census must never fail in"*. So a shared-authority change would
///   convert a fail-CLOSED instrument into a fail-OPEN one, across **every**
///   census that consumes it, in order to close one fail-open here. The trade is
///   the wrong way round by an order of magnitude.
///
///   **The warrant is `code_span`'s rustdoc guarantee and NOT any arm of this
///   module**, stated because the obvious supporting detail does not support it:
///   the committed planted input tests a needle AFTER a literal and would
///   survive a literal-skipping change to `code`, so it is not what forbids the
///   change. The guarantee is.
///
///   A local repair in [`expression_end`] is a change to THIS INSTRUMENT, not to
///   any phase's subject and not to a shared authority, which is what the
///   ATTRIBUTION paragraph below turns on.
///
/// **ATTRIBUTION: NOTHING IS OWED TO A LATER PHASE, AND THAT IS THE THIRD THING
/// THAT CHANGED HERE.** The fail-open this type replaces was attributed to no
/// phase at all AND was nowhere written down — **undeclared and unowned**, in
/// the preamble's vocabulary, which is the worst of the available states for a
/// hole in a structural instrument. None of the FOUR
/// items above inherits that attribution, and none needs to — **but for two
/// different reasons, and collapsing them into one is how the totality in (3)
/// got written.** The first three either RED on arrival (the two limit shapes)
/// or run in the fail-CLOSED direction (over-reach), so for those three there is
/// no obligation to place. The FOURTH runs fail-OPEN and so rests on no such
/// argument: **it IS unowned — no phase's arrival closes it** — and what keeps
/// it out of the UNDECLARED-and-unowned state the preamble counts is that it is
/// DECLARED, with its direction, its reachability and its named repair, so it is
/// adjudicable. Its repair is a change to this file's own depth walk rather than
/// to any later phase's subject, so no later phase's scope has to grow to absorb
/// it either — **a separate fact, and NOT the reason it is owned, because it is
/// not owned.** A phase-3 executor leaning on this arm as the no-totaling
/// prohibition's only standing enforcement should read the fourth bullet before
/// treating a COMPLETE window as a whole chain.
///
/// **A measurement may sharpen a declaration; it may not retire one by
/// relabelling it.** This declaration is retired by a CODE change that removes
/// its subject — the budget is gone from the file, not re-described — and what
/// replaces it is the narrower true statement above, with the four things the
/// instrument still cannot see named rather than absorbed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ChainTailLimit {
    /// No enclosing `fn` body is derivable for the reader's line, so there is
    /// no bound to walk to and the chain's end cannot be located.
    NoEnclosingFnBody,
    /// The walk reached its last admissible line without [`expression_end`]
    /// finding the chain's boundary. From [`reader_chained_tail`] that means the
    /// chain outran its own enclosing `fn` body; from
    /// [`chained_tail_within`] with a caller-named bound it means the boundary
    /// lies beyond the window the caller asked for, which is how a planted leg
    /// reproduces the superseded line-budget window through this same extractor.
    ReachedScanLimit,
}

/// A reader's chained expression BEYOND its own line, and whether the scan
/// reached that expression's END.
///
/// The two are returned TOGETHER rather than the text alone, because the text
/// alone cannot distinguish "the chain ends here" from "I stopped looking" —
/// and it was that indistinguishability, not the window's width, that made the
/// old line budget a fail-open. See [`ChainTailLimit`].
#[derive(Clone, PartialEq, Eq, Debug)]
struct ChainTail {
    /// The continuation text, up to the boundary when one was found.
    text: String,
    /// `None` when the chain's end was located — the window is COMPLETE and
    /// [`forbidden_totaling`]'s verdict over it is final. `Some(_)` when it was
    /// not, which the arm reports as a failure in its own right.
    limit: Option<ChainTailLimit>,
}

impl ChainTail {
    /// A window whose chain ended where the scan could see it.
    fn complete(text: String) -> Self {
        Self { text, limit: None }
    }
}

/// Where does the reader's chained expression END inside `seg`, tracking bracket
/// depth across the call? `None` means it continues past `seg`.
///
/// The boundary is the first `,` or `;` at depth **0**, or the bracket that
/// closes the ENCLOSING group (depth below 0). Depth-aware rather than a plain
/// `find(',')` for a measured reason: `.map_or(seat, |c| c)` carries a comma
/// INSIDE its own parens, so a depth-blind boundary would cut the window before
/// `has_identity_map_arm` could see the identity arm.
fn expression_end(seg: &str, depth: &mut i32) -> Option<usize> {
    for (at, ch) in seg.char_indices() {
        match ch {
            '(' | '[' | '{' => *depth += 1,
            ')' | ']' | '}' => {
                *depth -= 1;
                if *depth < 0 {
                    return Some(at);
                }
            }
            ',' | ';' if *depth == 0 => return Some(at),
            _ => {}
        }
    }
    None
}

/// The part of the reader's chained expression that lives BEYOND its own line.
///
/// **WHY THIS EXISTS: `rustfmt` SPLITS A READER CHAIN AND THE PROHIBITION WAS
/// LINE-LOCAL.** `forbidden_totaling` scans the reader line's tail, and the arm
/// skips any line naming no reader needle — so a totaling whose `.unwrap_or(..)`
/// landed on the NEXT line escaped entirely. The shape is already in the tree:
/// `ai_support/evoke.rs`'s reader sits alone on its line with `.is_some_and(..)`
/// below it, because the chain exceeded the line width. Adding an
/// `.expect("…")` message to a site at that depth is enough to produce it, and in
/// phase 3 totaling an absent controller into a seat is behaviourally wrong with
/// this arm as its only standing enforcement.
///
/// **PURELY ADDITIVE — and this is now true BY CONSTRUCTION rather than by
/// assertion, which it was not when first written.** The tail is returned as its
/// own value and handed to `forbidden_totaling` as a SEPARATE parameter, so it
/// can only extend the scanned region; it cannot move `reader_end`. The first
/// draft had the caller concatenate tail onto the line, and because `reader_end`
/// is an `rfind`, a needle in the tail moved it INTO the tail and the reader's
/// own line dropped out of the scan — the opposite of additive, and fail-OPEN.
/// The claim and the mechanism now agree; see `forbidden_totaling`'s rustdoc for
/// the measurement that showed it latent (0 of 64 non-empty tails carried a
/// needle) and the leg that holds the repair.
///
/// The remaining imprecision runs the same way as the line-local scan's: a
/// sibling expression inside the window can raise a spurious red, which is this
/// census's stated fail-CLOSED direction ("spurious red, never a missed site").
/// MEASURED over the four roots at this base: line-local **0** violations,
/// chained-expression **0** — so the widening introduces no false red here, and
/// the paired plant in `planted_inputs_discriminate_every_arm` shows it reaches a
/// split chain the line-local window cannot see.
///
/// **THE WINDOW IS BOUNDED BY THE ENCLOSING `fn` BODY AND BY NOTHING ELSE — no
/// line budget, and no silent truncation.** See [`ChainTailLimit`] for the rule,
/// for why a derived bound is admissible where a budget was not, and for the
/// four things this instrument still cannot see — one of which, the depth walk's
/// literal-blind UNDER-reach, runs fail-OPEN and bears on this window's claim to
/// be COMPLETE. Here only the ORDERING needs
/// stating, because getting it wrong manufactures a false red: the "does this
/// chain continue past the reader's own line?" question is asked FIRST, through
/// a deliberately EMPTY window, and only a chain that does continue goes on to
/// need a bound. Asked the other way round, every reader whose chain ends on its
/// own line and which happens to sit where no enclosing `fn` is derivable would
/// red as unbounded while being perfectly complete.
///
/// AT MODULE SCOPE so the planted arm exercises the SAME extractor the real arm
/// uses, which is this file's standing requirement for a detector whose live
/// population is empty. The bound is what makes that requirement COST something
/// here: a fixture must now carry an enclosing `fn` line and its closing brace,
/// or it exercises [`ChainTailLimit::NoEnclosingFnBody`] instead of the scan.
fn reader_chained_tail(lines: &[&str], i: usize) -> ChainTail {
    // AN EMPTY WINDOW FIRST — see the rustdoc's ordering paragraph. This asks
    // only whether the chain continues past the reader's own line, and it is
    // asked BEFORE a bound is derived so that a complete chain can never be
    // reported as unbounded.
    let own_line_only = chained_tail_within(lines, i, i + 1);
    if own_line_only.limit.is_none() {
        return own_line_only;
    }
    match enclosing_fn_body_end_in(lines, i + 1) {
        // INCLUSIVE of the closing line, because the enclosing `}` IS the
        // boundary at a chain that runs to its function's tail expression, and a
        // walk that stops short of it would not VISIT the line it needs to find.
        Some(last) if last > i + 1 => chained_tail_within(lines, i, last),
        // At or before the reader's own line means no usable bound: an empty
        // SCAN window scans nothing, which is the fail-OPEN direction, so this
        // is reported rather than returned as a short tail. See
        // `enclosing_fn_body_end`'s rustdoc for why the same approximation is
        // fail-CLOSED at the alias call site and fail-OPEN here.
        _ => ChainTail {
            text: String::new(),
            limit: Some(ChainTailLimit::NoEnclosingFnBody),
        },
    }
}

/// [`reader_chained_tail`]'s walk over the continuation lines after `i`, scanning
/// up to and INCLUDING the 1-based line `last`.
///
/// **ONE CONVENTION, AND IT IS THE CALL SITE'S.** `last` is a **1-based line
/// number** — the same thing [`enclosing_fn_body_end_in`] returns ("the 1-based
/// line on which the `fn` body enclosing `line` CLOSES"), and what the primary
/// caller hands straight to this parameter — so the two read identically and a
/// reader moving between them converts nothing. The walk VISITS line `last`:
/// `take(last)` over a 0-based slice ends at 0-based index `last - 1`, and that
/// index IS 1-based line `last` (clamped to the slice's end, so a `last` past the
/// input shortens the window rather than reaching past it). `last = i + 1`
/// therefore still scans nothing, which is what [`reader_chained_tail`]'s empty
/// continuation probe rests on.
///
/// **THE BOUNDARY LINE IS VISITED ON PURPOSE, and a later tightening of this walk
/// for cost is the realistic threat this paragraph exists for.** At a chain that
/// runs to its function's tail expression the enclosing `}` IS the boundary —
/// [`expression_end`] locates it by going depth-below-0 on that very brace — so a
/// walk stopping one line short would never visit the line it needs and would
/// report [`ChainTailLimit::ReachedScanLimit`] over a COMPLETE chain. That is the
/// fail-open direction the derived bound closed, and the caller's comment at the
/// `Some(last) if last > i + 1` arm states the same thing from the other side.
///
/// **THE WORKED EXAMPLE IS THE CLOSING-BRACE CASE, because it is the only shape
/// that discriminates the two readings of `last`.** In
/// [`planted_inputs_discriminate_every_arm`]'s long-chain fixture — 11 lines with
/// its reader at `i = 1` — the derived bound is `last = 11` and the boundary is
/// found on 1-based line **11**, the fixture's own final `}`. Drop line `last`
/// from the walk and that leg's `derived_window.limit == None` assertion REDS. A
/// superseded draft of this rustdoc called the scan "EXCLUSIVE of `last` itself"
/// while also calling `last` a 1-based line, and offered "`last = i + 1` scans
/// nothing" as its example; that example holds under BOTH readings, which is
/// precisely why two mutually inconsistent halves survived here unnoticed.
///
/// The bound is a PARAMETER rather than derived here for one reason: it lets a
/// planted leg drive the superseded line-budget window through the SAME
/// extractor the real arm uses, which is the only way to witness that the
/// budget-free bound changed what the arm can see. A plant that re-implemented a
/// six-line walk would witness its own arithmetic.
fn chained_tail_within(lines: &[&str], i: usize, last: usize) -> ChainTail {
    let half = code(lines[i]);
    let Some(reader_end) = READER_NEEDLES
        .iter()
        .filter_map(|n| half.rfind(n).map(|at| at + n.len()))
        .max()
    else {
        return ChainTail::complete(String::new());
    };
    // DEPTH STARTS AT 1, not 0: every reader needle ends with `(`, so
    // `reader_end` sits INSIDE the reader call's own parens. Starting at 0 makes
    // that call's own `)` look like the end of the enclosing group and the window
    // closes immediately — MEASURED: at depth 0 the tail is empty at every site,
    // so the whole chained-expression widening silently reverts to line-local.
    let mut depth = 1i32;
    if expression_end(&half[reader_end..], &mut depth).is_some() {
        // The chain ends on the reader's own line; the line-local scan has it.
        return ChainTail::complete(String::new());
    }
    let mut out = String::new();
    for line in lines.iter().take(last.min(lines.len())).skip(i + 1) {
        let seg = code(line);
        out.push(' ');
        match expression_end(seg, &mut depth) {
            Some(end) => {
                out.push_str(&seg[..end]);
                return ChainTail::complete(out);
            }
            None => out.push_str(seg),
        }
    }
    ChainTail {
        text: out,
        limit: Some(ChainTailLimit::ReachedScanLimit),
    }
}

/// Does this line carry a FORBIDDEN totaling OF THE CONTROLLER READ?
///
/// `half` is the reader's OWN code half; `tail` is the continuation of its
/// chained expression beyond that line ([`reader_chained_tail`]), or `""`.
///
/// **THE TWO ARE SEPARATE PARAMETERS RATHER THAN ONE CONCATENATED STRING, AND
/// THAT SEPARATION IS THE WHOLE CORRECTNESS ARGUMENT.** `reader_end` is found by
/// `rfind` over the needles, i.e. by the LAST needle occurrence. When the tail
/// was concatenated into `half` by the caller, a needle *in the tail* sat at a
/// later offset than the one on the reader's own line, so `reader_end` landed
/// INSIDE the tail and `after` no longer covered the reader's own line at all —
/// a `.unwrap_or(..)` on that line then went unseen. That is **fail-OPEN**, in an
/// arm whose own doc claims "spurious red, never a missed site", and it is the
/// defect shape a claim of "PURELY ADDITIVE … the reader's own line is still
/// scanned exactly as before" conceals: additive by ASSERTION while the mechanism
/// can still move the window's start, which is false in general and not merely
/// imprecise. Measured when found and re-measured at this base, and stated
/// WITHOUT the two population sizes it used to carry, because both move whenever
/// a reader site is added or its chain is respelled while the load-bearing fact
/// does not: the PLAIN-occurrence population is a different one from the arm's
/// and the wider one, since it still holds the readers' own `fn ` definition
/// lines that `call_occurrences` drops; **no** line names two needles; and
/// **0** non-empty tails carry a needle — latent, never live. Repaired at the
/// MECHANISM: `reader_end` is now derived from
/// `half` alone, so the tail can only ever EXTEND `after`, and "additive only"
/// is true by construction rather than by the population happening to cooperate.
/// Its paired negative is the tail-needle leg in
/// `planted_inputs_discriminate_every_arm`.
///
/// `warrant` is the named `5-K`/`5-P` warrant the site's tag carries, if any.
/// **THE TERM-5 ASSERT-PRESENT EXEMPTION IS EXPLICIT, NOT INCIDENTAL**: an
/// assert-present site on a NAMED warrant is outside class B by term 5's own
/// licence, and it is load-bearing for a reason that is NOT this arm's
/// position-awareness: the whole `5-K` resolution-path cluster and the one `5-P`
/// site chain their `expect` after the reader call, and every one of them would
/// RED without the exemption. **MEASURED at this base, and stated without a
/// cardinality because a per-shape count here is the census's own arms to
/// regenerate: 0** of those sites carry the assert-present ONLY in the chained
/// TAIL — every one of them has it on the reader's OWN line. So a line-local arm
/// would need this exemption exactly as much, and a reason keyed on the widening
/// is a cause asserted about an instrument's reach without running the
/// instrument over it. The
/// planted arm therefore PAIRS a licensed site that must PASS against an
/// unlicensed one that must RED, so this arm cannot be satisfied by a predicate
/// that exempts everything — and it also pins that term 5 licenses an
/// ASSERTION and never a FALLBACK, which is what "5-P is a warrant, not an
/// exemption" means.
fn forbidden_totaling(half: &str, tail: &str, warrant: Option<Term5Warrant>) -> Option<String> {
    // `half` ALONE — never `half` + `tail`. See the rustdoc above: a needle in
    // the tail would otherwise drag `reader_end` past the reader's own line.
    let reader_end = READER_NEEDLES
        .iter()
        .filter_map(|n| half.rfind(n).map(|at| at + n.len()))
        .max()?;
    let scanned = format!("{}{tail}", &half[reader_end..]);
    let after = scanned.as_str();
    for bad in FORBIDDEN {
        if after.contains(bad) {
            return Some(format!(
                "`{bad}` CHAINED AFTER a reader call. `unwrap_or(self_seat)` answers false \
                 BY ACCIDENT and `unwrap_or(any_other_seat)` answers true; neither is a \
                 narrowing. There is deliberately no seventh question and no term for \
                 totaling the Option back into a seat, and a term-5 warrant does NOT \
                 license one: it licenses an ASSERTION only."
            ));
        }
    }
    if has_identity_map_arm(after) {
        return Some(
            "`map_or`/`map_or_else` with an IDENTITY map arm chained after a reader call: a \
             totaling spelled to evade the `unwrap_or` bullets. Clippy lints only two of its \
             four spellings, so this arm closes all four independently of the toolchain."
                .to_string(),
        );
    }
    if (after.contains(".expect(") || after.contains(".unwrap()")) && warrant.is_none() {
        return Some(
            "`expect`/`unwrap` CHAINED AFTER a reader call, with NO term-5 classification in \
             the site's tag. An assertion is admissible only on a NAMED warrant (`5-K` or \
             `5-P`)."
                .to_string(),
        );
    }
    None
}

/// What ONE reader line contributes to the no-totaling arm — the closed set of
/// defect shapes that arm admits.
///
/// A typed set rather than rendered strings, for the reason the vocabulary gives
/// everywhere else: the arm's failure messages are prose a plant cannot assert
/// on without pinning that prose, while the SHAPES are what the arm closes. The
/// `Totaling` payload is `forbidden_totaling`'s own reason and is carried
/// through rather than re-derived, so a plant asserts the shape and the arm
/// prints the reason.
#[derive(Clone, PartialEq, Eq, Debug)]
enum NoTotalingDefect {
    /// The scan could not see where the reader's chain ENDS, so a `FORBIDDEN`
    /// spelling beyond its window is unscanned. See [`ChainTailLimit`].
    UnscannableChain(ChainTailLimit),
    /// A forbidden totaling inside the window that WAS scanned.
    Totaling(String),
}

/// The no-totaling defects ONE reader line carries, window and all.
///
/// AT MODULE SCOPE so the planted arm exercises the SAME verdict the real arm
/// uses — this file's standing requirement. It was UNMET for the
/// incomplete-window class while that branch lived in the arm body: the plants
/// could witness that [`reader_chained_tail`] REPORTS a limit, but nothing
/// witnessed that the arm RAISES it, and an arm that computes a signal and drops
/// it is the same fail-open shape as not computing it. The two classes are
/// returned TOGETHER and in this order because a window that was cut short may
/// still carry a violation in the part it did see.
fn reader_line_defects(
    lines: &[&str],
    i: usize,
    warrant: Option<Term5Warrant>,
) -> Vec<NoTotalingDefect> {
    let half = code(lines[i]);
    let tail = reader_chained_tail(lines, i);
    let mut out = Vec::new();
    if let Some(limit) = tail.limit {
        out.push(NoTotalingDefect::UnscannableChain(limit));
    }
    if let Some(why) = forbidden_totaling(half, &tail.text, warrant) {
        out.push(NoTotalingDefect::Totaling(why));
    }
    out
}

/// The arm's prose for one incomplete window.
///
/// Separate from [`reader_line_defects`]' verdict so a plant asserts the SHAPE
/// and never this text — the same split the term-5 defect set takes.
fn unscannable_chain_message(limit: ChainTailLimit) -> &'static str {
    match limit {
        ChainTailLimit::ReachedScanLimit => {
            "THE CHAIN'S END IS NOT VISIBLE: the depth walk reached this reader's enclosing \
             `fn` body WITHOUT finding the expression's boundary, so a `FORBIDDEN` totaling \
             spelled past that point is UNSCANNED. An expression cannot outlive the body it is \
             written in, so this is a defect in the walk or in the brace counting that derives \
             the bound — not a chain that is merely long. It reds rather than truncating \
             silently, which is the whole difference between this bound and the line budget it \
             replaced."
        }
        ChainTailLimit::NoEnclosingFnBody => {
            "NO ENCLOSING `fn` BODY: this reader's chain continues past its own line and no \
             enclosing function body is derivable, so there is no bound to scan to and a \
             `FORBIDDEN` totaling in the continuation is UNSCANNED. A reader at module scope — \
             in a `const` or `static` initializer — is the shape that reaches here. Scanning \
             nothing would be the fail-OPEN direction, so it is reported instead."
        }
    }
}

/// §10.5's no-totaling prohibition, on **two** classes of line: **(A)** a line
/// that names a reader, and **(B)** a line named as a WRITE-USE by an `alias`
/// tag's enumeration.
///
/// On class A, `expect`/`unwrap` require a term-5 classification in the site's
/// tag. On class B they are forbidden **unconditionally**, with no carve-out,
/// because a write carries no term and so can hold no `5-K`/`5-P` warrant for a
/// carve-out to except — and because `rustc`'s own `help` at a `local` site
/// MEASURED in this phase suggests `.expect("REASON")`, which makes the
/// unconditional form the only one that survives contact with an executor.
///
/// (Stated without a count, deliberately. A per-shape cardinality written here
/// — "the one `local` site in this phase" — is a snapshot the next landed site
/// falsifies, in the very file that enforces the grammar. Per the
/// reformulation-not-refresh rule a falsified snapshot is repaired by restating
/// it so no later base can falsify it again, not by bumping a numeral: the
/// load-bearing fact is that the
/// toolchain's suggestion at such a site is the one repair the vocabulary reds,
/// which is true of every `local` site and of however many there are. The
/// per-shape cardinality is the census's own arms to regenerate.)
///
/// **The list is NOT the operative test on either class.** On class A the
/// mechanism is term-absence. On class B it is the closed three-behaviour
/// enumeration. The spellings below are named because they are the ones this
/// codebase reaches for, not because the prohibition is a list a fresh spelling
/// could step around. In particular `map_or`/`map_or_else` with an IDENTITY map
/// arm is a totaling spelled to evade the first two bullets, and clippy lints
/// only two of its four spellings — so this arm must close all four
/// independently of the toolchain.
///
/// **THE SCANNED WINDOW IS THE READER'S CHAINED EXPRESSION, NOT ITS LINE** —
/// the function name is older than the reach and understates it. Class A's
/// window runs from the reader call forward through [`reader_chained_tail`] to
/// the expression's own boundary, because `rustfmt` splits a chain that exceeds
/// the line width and this loop `continue`s past any line naming no needle: a
/// `.unwrap_or(seat)` one line below the reader was previously invisible, and
/// `ai_support/evoke.rs` already carries the split shape. The widening is
/// ADDITIVE **by construction** — the line and its tail are passed to
/// `forbidden_totaling` as separate parameters, so the tail cannot move
/// `reader_end` off the reader's own line — so its imprecision is a spurious
/// red, never a missed site. (THE SEPARATION IS LOAD-BEARING, NOT A STYLE
/// CHOICE: concatenated, a needle in the tail moves `reader_end` INTO the tail
/// and drops the reader's own line out of the scan — fail-OPEN under a doc
/// claiming the opposite, and witnessed by the paired plant leg.)
/// MEASURED over the four roots at this base: **0** violations line-local and
/// **0** chained-expression, i.e. the widening false-reds nothing here, and the
/// paired plant witnesses that it reaches what the line-local window could not.
///
/// **THIS ARM ALSO REDS WHEN IT CANNOT SEE A CHAIN'S END**, and that second
/// failure class is what converts it from fail-OPEN to fail-CLOSED. The window
/// is bounded by the enclosing `fn` body rather than by a line count, and an
/// incomplete window is REPORTED rather than returned as a short tail — so a
/// `FORBIDDEN` spelling appended beyond anything the scan could reach can no
/// longer leave this arm green. The two classes share one failure list on
/// purpose: a window that was cut short may still carry a violation in the part
/// it DID see, and reporting only the truncation would drop it.
/// See [`ChainTailLimit`] for the rule and for what remains unseen.
#[test]
fn no_reader_line_totals_the_option_into_a_seat() {
    let mut failures = Vec::new();
    for (prefix, root) in reader_roots() {
        for path in rs_files(&root) {
            let src =
                std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
            let rel = format!(
                "{prefix}/{}",
                path.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            );
            let tags = tags_in_source(&src);
            let by_end: BTreeMap<usize, &Tag> = tags.iter().map(|t| (t.end_line, t)).collect();
            let lines: Vec<&str> = src.lines().collect();
            for (i, line) in lines.iter().enumerate() {
                let ln = i + 1;
                let half = code(line);
                let names_reader = READER_NEEDLES.iter().any(|n| call_occurrences(half, n) > 0);
                if !names_reader {
                    continue;
                }
                let tag = by_end
                    .get(&ln)
                    .filter(|t| t.trailing)
                    .or_else(|| by_end.get(&ln.saturating_sub(1)).filter(|t| !t.trailing));
                let warrant = tag.and_then(|t| tag_warrant(t.nearest_head()));
                // THE SCANNED WINDOW IS THE READER'S WHOLE CHAINED EXPRESSION,
                // not just its line: `rustfmt` splits a chain that exceeds the
                // line width, and a `.unwrap_or(seat)` on the continuation line
                // escaped a line-local scan entirely (that line names no needle,
                // so the loop above `continue`s past it). The line and its tail
                // are passed SEPARATELY, never concatenated here: concatenating
                // let a needle in the tail move `reader_end` off the reader's own
                // line, which was a fail-OPEN. Additive only, now by
                // construction — see `forbidden_totaling`'s rustdoc.
                //
                // AN INCOMPLETE WINDOW IS A FAILURE OF THIS ARM, not a quieter
                // verdict from it — and the per-line verdict lives at module
                // scope (`reader_line_defects`) so the plants exercise BOTH
                // classes through the same composition this walk uses.
                for defect in reader_line_defects(&lines, i, warrant) {
                    failures.push(match defect {
                        NoTotalingDefect::UnscannableChain(limit) => {
                            format!("{rel}:{ln} — {}", unscannable_chain_message(limit))
                        }
                        NoTotalingDefect::Totaling(why) => format!("{rel}:{ln} — {why}"),
                    });
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "NO-TOTALING PROHIBITION VIOLATIONS AND UNSCANNABLE READER CHAINS:\n  {}",
        failures.join("\n  ")
    );
}

/// A term-5 tag must name its warrant KIND, and nothing else satisfies the
/// grammar. FOUR shapes red as unclassified: a term-5 tag naming NEITHER kind; a
/// `5-K` tag naming no guarding construct; a `5-K` tag carrying no
/// `Admitted kind set: {…}` segment; and a `5-P` tag naming no `FIVE_P_ROSTER`
/// entry, or naming one the roster does not carry.
///
/// Parts 1 and 4 are fully machine-decidable (a token check against the tag
/// alphabet; a membership test against the roster's string set). Parts 2 and 3
/// land as **presence** checks — which is what keeps them reds rather than
/// aspirations — and what a presence check CANNOT judge is named as a fail-open
/// residual in this module's own header.
#[test]
fn every_term_5_tag_names_its_warrant_kind_and_its_admitted_kinds() {
    let mut failures = Vec::new();
    let roster: BTreeSet<&str> = FIVE_P_ROSTER.iter().map(|(s, _)| *s).collect();
    let mut five_p_sites: BTreeSet<String> = BTreeSet::new();
    for (prefix, root) in reader_roots() {
        for path in rs_files(&root) {
            let src =
                std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
            let rel = format!(
                "{prefix}/{}",
                path.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            );
            for tag in tags_in_source(&src) {
                // PER HEAD, against each head's OWN segment — never over the
                // merged run and never over the nearest head alone. See
                // `Tag::heads` for why those two fail open in opposite
                // directions, and `term_5_head_defects` for the verdict itself,
                // which lives at module scope so the plants exercise it.
                let fname = enclosing_fn(&src, tag.end_line).unwrap_or_default();
                let id = format!("{rel}::{fname}");
                let defects = term_5_tag_defects(&tag, &id, &roster);
                // A `5-P` head whose site the roster DOES carry joins the
                // roster-growth arm's site set, and it does so independently of
                // this tag's other defects: an entry whose site exists but whose
                // tag is malformed must red as a MALFORMED TAG and NOT also as
                // an ORPHAN, whose message would then be a false statement about
                // a roster that had not moved.
                if !defects.contains(&Term5Defect::PhaseOrderingUndeclared)
                    && tag
                        .heads()
                        .any(|head| tag_warrant(head) == Some(Term5Warrant::PhaseOrdering))
                {
                    five_p_sites.insert(id.clone());
                }
                for defect in defects {
                    failures.push(match defect {
                        Term5Defect::NoWarrantKind => format!(
                            "{rel}:{} — term-5 tag naming NEITHER warrant kind. Term 5 admits \
                             two kinds, `5-K` (kind warrant) and `5-P` (phase-ordering \
                             warrant); they are NOT interchangeable and a tag naming neither \
                             reds.",
                            tag.end_line
                        ),
                        Term5Defect::KindNamesNoConstruct => format!(
                            "{rel}:{} — `5-K` tag naming no guarding construct. A guard that \
                             sits AFTER the read does not warrant it, and a guard on one of \
                             several inbound paths does not warrant it.",
                            tag.end_line
                        ),
                        Term5Defect::KindNamesNoAdmittedKinds => format!(
                            "{rel}:{} — `5-K` tag carrying no `Admitted kind set: {{…}}` segment.",
                            tag.end_line
                        ),
                        Term5Defect::PhaseOrderingUndeclared => format!(
                            "{rel}:{} — UNDECLARED `5-P` tag: `{id}` is not in FIVE_P_ROSTER. A \
                             DECLARED 5-P tag classifies; an undeclared one reds exactly as a \
                             warrant-less term-5 tag does. Parent-charter 3c must re-warrant, \
                             widen or refuse every roster site before it lands.",
                            tag.end_line
                        ),
                        Term5Defect::PhaseOrderingOmits3c => format!(
                            "{rel}:{} — `5-P` tag not stating the no-push-until-3c precondition.",
                            tag.end_line
                        ),
                    });
                }
            }
        }
    }
    // The roster-growth arm, EQUAL in both directions.
    for (site, _) in FIVE_P_ROSTER {
        assert!(
            five_p_sites.contains(*site),
            "ORPHAN FIVE_P_ROSTER ENTRY `{site}` — a roster entry with no `5-P`-tagged site. \
             Either the site was retagged (in which case parent-charter 3c inherits a figure \
             that no longer matches the tree) or it was deleted. A roster that silently moved \
             is a phase-1 escape and is reported as one."
        );
    }
    assert!(
        failures.is_empty(),
        "TERM-5 TAG DEFECTS:\n  {}",
        failures.join("\n  ")
    );
}

/// What ONE term-3 head's own segment fails to carry — the closed set of defect
/// shapes the term-3 grammar admits.
///
/// A typed set rather than rendered strings, for the reason the vocabulary gives
/// everywhere else: the arm's failure messages are prose a plant cannot assert on
/// without pinning that prose, while the SHAPES are what the grammar closes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Term3Defect {
    /// A term-3 tag naming no destination surface — no `→` segment.
    NamesNoDestinationSurface,
    /// A term-3 tag carrying no "must SHOW absence rather than decide with it"
    /// sentence.
    ///
    /// **THE GRAMMAR IS ONE SPELLING** — the emphatic `SHOW` this verdict's own
    /// arm quotes in its failure message. A second, lowercase spelling was
    /// admitted alongside it by a disjunct that NO tag in the walked roots and NO
    /// planted leg exercised, so deleting it was undetectable by every arm and
    /// every plant in this file. A tolerance with no leg is a dead limb, in a file
    /// whose own standard is a leg per limb; the limb is gone rather than armed by
    /// a sixth plant, because nothing ever asked for the second spelling to be
    /// legal. A tag spelling the token lowercase therefore REDS.
    ///
    /// **THE CONTRAST THAT DECIDED IT, rather than the smaller diff:**
    /// [`is_absence_true_head`] admits two spellings of ITS token and that
    /// tolerance IS armed — the planted term-1b family carries a leg asserting
    /// the lowercase spelling names the same class. A tolerance this file means
    /// to keep gets a leg; this one never had one.
    OmitsMustShowAbsence,
    /// A term-3 tag naming no widening phase.
    NamesNoWideningPhase,
}

/// The term-3 defects ONE head's own segment carries.
///
/// AT MODULE SCOPE so the planted arm exercises the SAME verdict the real arm
/// uses — this file's standing requirement, and it was UNMET here while this
/// verdict lived in the arm body as three inline `contains` tests. What stood in
/// for a plant was two assertions about strings the test had just built, which
/// witnesses the FIXTURE and never the predicate: the identical defect
/// [`term_5_head_defects`] was lifted to module scope to repair, and term 3 is
/// the arm that lift left behind.
///
/// The SCREEN and the obligations are SEPARATE steps rather than one conjunction,
/// exactly as [`absence_true_head_defects`] does it, so a head that is not of
/// this class returns no defects instead of being indistinguishable from one that
/// satisfies every obligation. The screen's predicate is the arm's own, moved
/// unchanged — `CTRL read 3 ` WITH its trailing space, which is what keeps it off
/// a `read 3`-prefixed sibling term.
fn term_3_head_defects(head: &str) -> Vec<Term3Defect> {
    if !head.contains("CTRL read 3 ") {
        return Vec::new();
    }
    let mut out = Vec::new();
    if !head.contains('→') {
        out.push(Term3Defect::NamesNoDestinationSurface);
    }
    if !head.contains("SHOW absence") {
        out.push(Term3Defect::OmitsMustShowAbsence);
    }
    if !head.contains("phase 3") {
        out.push(Term3Defect::NamesNoWideningPhase);
    }
    out
}

/// Every term-3 defect a whole TAG carries, head by head against each head's own
/// segment — the real arm's per-tag verdict, so a plant can exercise the
/// composition and not only the leaf.
///
/// PER HEAD, and both wrong readings fail open here exactly as [`Tag::heads`]
/// describes: over the merged [`Tag::text`] a neighbouring head's `→` satisfies
/// this head's obligation, while over [`Tag::nearest_head`] alone a non-last
/// term-3 head goes unchecked.
///
/// **NO planted merged-run leg witnesses that pair HERE, and the omission is
/// deliberate rather than an oversight.** [`Tag::heads`]'s rustdoc names its
/// merged-run legs BY A COUNT that nothing asserts, so minting a third would
/// falsify a live sentence in the same stroke that strengthened this arm. The
/// reading is the same one those legs already witness, over the same accessor,
/// and [`Tag::heads`] is also where the measurement making this gap LATENT
/// lives — multi-head runs in the walked roots, and which terms they carry.
/// **Deliberately not restated here**, since a second copy of a figure that
/// already has an owner is a second thing to go stale, which is this module's
/// own standing rule. Landing the leg therefore means re-stating that rustdoc's
/// count as a rule first.
fn term_3_tag_defects(tag: &Tag) -> Vec<Term3Defect> {
    tag.heads().flat_map(term_3_head_defects).collect()
}

/// A `3` tag must name its destination surface AND say why that surface must
/// SHOW absence rather than decide with it.
///
/// This is the arm that stops the deleted "term 3 if its destination merely
/// carries the value" fallback from being re-derived by a later author: a struct
/// field consumed as a controller downstream, an argument to an effect
/// installer, a `controller_override`, a `FilterContext` seat and a `then_some`
/// fold are all **seat decisions**, and tagging one of them term 3 is exactly
/// what term 6's closure obligation exists to prevent. AN INTERNAL SEAT IS NOT
/// SUCH A SURFACE.
#[test]
fn every_term_3_tag_names_its_surface_and_why_it_must_show() {
    let mut failures = Vec::new();
    for (prefix, root) in reader_roots() {
        for path in rs_files(&root) {
            let src =
                std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
            let rel = format!(
                "{prefix}/{}",
                path.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            );
            // PER HEAD, against each head's OWN segment — see `Tag::heads`. The
            // verdict is `term_3_head_defects`', at module scope, so this walk
            // and the planted legs cannot disagree. The `CTRL read 3 ` screen
            // moved WITH the verdict rather than staying here, because the
            // screen IS the verdict's first step — a copy of it in this body
            // would be a second place for the population rule to live, which is
            // the divergence `is_absence_true_head` exists to prevent.
            for tag in tags_in_source(&src) {
                for defect in term_3_tag_defects(&tag) {
                    failures.push(match defect {
                        Term3Defect::NamesNoDestinationSurface => format!(
                            "{rel}:{} — term-3 tag naming no destination surface.",
                            tag.end_line
                        ),
                        Term3Defect::OmitsMustShowAbsence => format!(
                            "{rel}:{} — term-3 tag with no \"must SHOW absence rather than \
                             decide with it\" sentence. An internal seat is not such a surface.",
                            tag.end_line
                        ),
                        Term3Defect::NamesNoWideningPhase => format!(
                            "{rel}:{} — term-3 tag naming no widening phase.",
                            tag.end_line
                        ),
                    });
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "TERM-3 TAG DEFECTS:\n  {}",
        failures.join("\n  ")
    );
}

/// What one head whose own-expression absence answer is TRUE fails to carry.
///
/// A typed set rather than a rendered string, for the reason the vocabulary
/// gives everywhere else: the arm's failure message is prose a plant cannot
/// assert on without pinning that prose, while the SHAPE is what the grammar
/// closes. One variant today, and the type is still the right shape — preamble
/// (ii) asks this class of head for a derivation and for nothing else, so a
/// second obligation would arrive as a second variant rather than as a second
/// `contains` inlined in the arm.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AbsenceTrueDefect {
    /// A head whose own-expression absence answer is TRUE and which carries no
    /// `Derivation:` sentence.
    NamesNoDerivation,
}

/// The absence-TRUE SCREEN. At module scope for the same reason the verdict
/// below is, and now for a second: the walking arm's REACH GUARD screens with
/// this function too, so the guard and the verdict cannot disagree about what
/// the population IS. Both spellings of the token are admitted.
fn is_absence_true_head(head: &str) -> bool {
    head.contains("absence=TRUE") || head.contains("absence=true")
}

/// The defects ONE head's own segment carries under the absence-TRUE grammar.
///
/// AT MODULE SCOPE so the planted arm exercises the SAME verdict the real arm
/// uses — this file's standing requirement, and it was UNMET here while this
/// verdict lived in the arm body. That mattered more at this arm than at the
/// others, because **this arm's live population is ONE**: the arm `continue`s on
/// every head lacking the token, so if that single tag were ever retagged the
/// arm would go green with its predicate never evaluated — the exact vacuity
/// this census exists to refuse, and not a hypothetical, since a repair
/// considered in this phase came one option away from emptying it. The planted
/// legs below make the predicate's reachability independent of the tree.
///
/// Both spellings of the token are admitted, as the arm always did. The
/// screening and the obligation are SEPARATE steps rather than one conjunction,
/// so a head that is not of this class returns no defects instead of being
/// indistinguishable from one that satisfies the obligation.
fn absence_true_head_defects(head: &str) -> Vec<AbsenceTrueDefect> {
    if !is_absence_true_head(head) {
        return Vec::new();
    }
    if head.contains("Derivation:") {
        return Vec::new();
    }
    vec![AbsenceTrueDefect::NamesNoDerivation]
}

/// Every absence-TRUE defect a whole TAG carries, head by head against each
/// head's own segment — the real arm's per-tag verdict, so a plant can exercise
/// the composition and not only the leaf.
///
/// PER HEAD, and both wrong readings fail open here exactly as [`Tag::heads`]
/// describes: over the merged [`Tag::text`] a neighbouring head's `Derivation:`
/// satisfies this head's obligation, while over [`Tag::nearest_head`] alone a
/// non-last absence-TRUE head goes unchecked. Both are witnessed by planted
/// legs.
fn absence_true_tag_defects(tag: &Tag) -> Vec<AbsenceTrueDefect> {
    tag.heads().flat_map(absence_true_head_defects).collect()
}

/// A tag whose own-expression absence answer is `true` MUST carry a derivation
/// sentence saying why — preamble (ii)'s record, and the only thing that makes a
/// misclassification visible at the site, where no per-term behavioural leg
/// reaches.
///
/// The verdict itself lives at module scope ([`absence_true_head_defects`]) so
/// the planted legs exercise it; this arm is the walk over the real tree.
#[test]
fn every_absence_true_tag_carries_its_derivation() {
    let mut failures = Vec::new();
    let mut screened = 0usize;
    for (prefix, root) in reader_roots() {
        for path in rs_files(&root) {
            let src =
                std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
            let rel = format!(
                "{prefix}/{}",
                path.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            );
            // PER HEAD, against each head's OWN segment — see `Tag::heads`.
            // The verdict is `absence_true_head_defects`', at module scope, so
            // this walk and the planted legs cannot disagree.
            for tag in tags_in_source(&src) {
                screened += tag.heads().filter(|h| is_absence_true_head(h)).count();
                for defect in absence_true_tag_defects(&tag) {
                    failures.push(match defect {
                        AbsenceTrueDefect::NamesNoDerivation => format!(
                            "{rel}:{} — a tag whose own-expression absence answer is TRUE and \
                             which carries no `Derivation:` sentence. A site classified under \
                             any term whose expression value for an absent controller is `true` \
                             is a classification that MUST state why.",
                            tag.end_line
                        ),
                    });
                }
            }
        }
    }
    // REACH-GUARD, and the whole of this arm's non-vacuity: its population is
    // ONE head, so deleting or retyping that single tag would leave the arm
    // green and indistinguishable from a correct one.
    //
    // THE FLOOR IS THE MEASUREMENT, not a round number. Measured at this
    // candidate over exactly these four `reader_roots()`:
    // `git grep -cE 'absence=(TRUE|true)'` returns ONE matching line, in
    // `engine/src/ai_support/mod.rs` — the tag that declares itself THE ONE
    // absence=true tag in this phase. Pattern-only control
    // `absence=(MAYBE|maybe)`, identical flags and scope, returns none; and the
    // ALTERNATION sub-pattern is exercised separately by
    // `absence=(TRUE|n/a)`, which returns many lines across many files, so the
    // ONE is a population and not a regex that never matched. Floor 1 on a
    // count is `> 0`, which is also the idiom
    // `every_line_keyed_coordinate_still_matches_its_reason` uses.
    //
    // The guard counts SCREENED HEADS rather than matching lines, through the
    // module-scope screen the verdict itself uses, so the reach guard and the
    // verdict cannot disagree about the population.
    assert!(
        screened > 0,
        "reach-guard: this arm screened ZERO absence=TRUE heads over the four reader \
         roots (measured floor at the phase's closing candidate: 1). A zero here is an \
         instrument that never fired, not a clean tree."
    );
    assert!(
        failures.is_empty(),
        "ABSENCE=TRUE TAGS WITHOUT A DERIVATION:\n  {}",
        failures.join("\n  ")
    );
}

/// The writer key's single admissible classification, spelled ONCE.
///
/// AT MODULE SCOPE so the verdict below and its planted legs cannot disagree
/// about what the admissible tag IS, and spelled as a whole fixed string rather
/// than assembled from parts: an assembled needle is invisible to the text grep
/// that audits this file from outside, which is the instrument that found the
/// defect this const repairs.
const WRITER_KEY_ADMISSIBLE_TAG: &str = "CTRL write kind-warranted-write";

/// What ONE writer-key member's tag gets wrong, if anything.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WriterKeyDefect {
    /// The member carries no classification tag at all.
    NoClassification,
    /// It carries one, but not the key's single admissible classification.
    NotTheAdmissibleClassification,
}

/// The writer-key VERDICT over one member's tag.
///
/// AT MODULE SCOPE so the planted arm exercises the SAME verdict the real arm
/// uses — this file's standing requirement, and the model is
/// [`line_keyed_entry_outcome`]. It was UNMET here, and measurably so: while
/// this verdict lived inline in the arm body, `WRITER_KEY_ADMISSIBLE_TAG`'s
/// spelling occurred exactly ONCE in this whole file, inside that body, so NO
/// plant could call it and the arm's `failures.is_empty()` was its only guard.
/// An arm whose population went to zero would then have been green and
/// indistinguishable from a correct one — the vacuity this census exists to
/// refuse, and not a hypothetical: charter phase 4 moves the exhaustive
/// `StackEntryKind` match INSIDE the write authority, which is exactly the
/// occasion that reshapes `replace_controller` and therefore this key.
///
/// The SCREENING and the OBLIGATION are separate steps, as in
/// [`absence_true_head_defects`]: a member with no tag is distinguished from one
/// whose tag is simply wrong, because the two have different repairs.
fn writer_member_defect(tag: Option<&str>) -> Option<WriterKeyDefect> {
    match tag {
        None => Some(WriterKeyDefect::NoClassification),
        Some(t) if !t.contains(WRITER_KEY_ADMISSIBLE_TAG) => {
            Some(WriterKeyDefect::NotTheAdmissibleClassification)
        }
        Some(_) => None,
    }
}

/// The writer key's single admissible classification is the KIND-WARRANTED
/// WRITE, and every member of the key takes it. A second write site, or a write
/// that bypasses the authority, reds.
///
/// This key is read-shaped nowhere: a write asks nothing of a controller, so it
/// takes no term from the question vocabulary.
#[test]
fn every_writer_key_member_goes_through_the_authority() {
    let census = walk_census();
    let mut failures = Vec::new();
    let mut writes = 0usize;
    for m in census.members.iter().filter(|m| m.key == Key::Write) {
        writes += 1;
        match writer_member_defect(m.tag.as_deref()) {
            Some(WriterKeyDefect::NoClassification) => failures.push(format!(
                "{}:{} — write with no classification",
                m.file, m.line
            )),
            Some(WriterKeyDefect::NotTheAdmissibleClassification) => failures.push(format!(
                "{}:{} — write whose tag is not the key's single admissible classification \
                 (`kind-warranted-write`)",
                m.file, m.line
            )),
            None => {}
        }
    }
    // REACH-GUARD, and the whole of this arm's non-vacuity on the EMPTINESS
    // axis: without it, "every write correctly tagged" and "no write detected"
    // are indistinguishable to `failures.is_empty()`, and the arm would report
    // green over an empty set while charter limb (ii)'s standing guarantee —
    // that EVERY write goes through the single authority — had quietly stopped
    // being asserted about anything.
    //
    // THIS COMMENT STATES NO POPULATION FIGURE, deliberately: a correctly tagged
    // new write site (phase 3-iii's write-authority leg was one) falsifies any
    // figure written here, and the arm does not need one. Regenerate the key's
    // `.replace_controller(` members with
    //   git grep -n '\.replace_controller(' -- crates/engine/src \
    //     crates/phase-ai/src crates/manabrew-compat/src crates/phase-llm/src
    // and corroborate them by partitioning `CTRL ` over the same four roots into
    // `CTRL read ` and `CTRL write ` (whole-pattern control `CTRLZZ ` 0): the
    // `CTRL write ` lines and the members correspond file by file, so neither
    // command is a regex that never matched.
    //
    // THE ASSERTION IS A FLOOR AND DELIBERATELY NOT AN EXACT OCCUPANCY, and the
    // reason is a detection argument rather than a convenience: the loop above
    // already visits EVERY member and reds any new one that is untagged or
    // mistagged, so the GROWING direction is covered by the verdict itself. An
    // exact-occupancy assertion would therefore add no detection while reding on
    // a correctly tagged NEW write site — a false red whose only available repair
    // is to bump the number, which is the staleness treadmill this census exists
    // to refuse.
    // Ways the population goes to ZERO, which the floor does catch:
    // `WRITER_KEY_TYPED_EXEMPT` growing; a rename or reshaping of
    // `replace_controller`; or the raw-write index/chain conjunct missing a new
    // spelling.
    assert!(
        writes > 0,
        "reach-guard: this arm detected ZERO writer-key members over the four reader roots. \
         A zero here is an instrument that never fired, not a tree without writes — and it \
         would leave charter limb (ii) asserted about nothing."
    );
    assert!(
        failures.is_empty(),
        "WRITER-KEY DEFECTS — a second write site, or a write that bypasses the authority, \
         reds:\n  {}",
        failures.join("\n  ")
    );
}

/// Caller-side `5-K` composition is guarded by its roster: the census asserts
/// each composed symbol's measured caller count, so a THIRD caller reds rather
/// than quietly unwarranting the read.
#[test]
fn caller_composed_5k_rosters_still_match_the_tree() {
    let mut failures = Vec::new();
    for (rel, symbol, expected, _reason) in FIVE_K_CALLER_COMPOSED {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(rel.strip_prefix("engine/").unwrap_or(rel));
        let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
        let needle = format!("{symbol}(");
        let mut callers = 0usize;
        for line in src.lines() {
            let half = code(line);
            callers += call_occurrences(half, &needle);
        }
        if callers != *expected {
            failures.push(format!(
                "{rel}::{symbol} — measured {callers} call sites, roster declares {expected}. \
                 Caller-side `5-K` composition is NOT stable under a new caller: an enumerated \
                 caller set can be silently invalidated by a third caller, and no population \
                 mutation reds that, because a new caller is not a new member. Re-measure the \
                 caller set and re-establish that EVERY caller carries an admissible kind \
                 construct BEFORE the call, or refuse the composition and escalate the site."
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "CALLER-COMPOSED 5-K ROSTER DRIFT:\n  {}",
        failures.join("\n  ")
    );
}

/// The push-side arm. An occupancy of the controllerless constructor's
/// ASSOCIATED-FUNCTION (path) call spelling — `StackEntry::combat_damage(`, a
/// type-qualified path with no receiver and therefore no dot it could ever
/// acquire, which is NOT the reader key's deliberately-dotless METHOD spelling —
/// in any walked `src` root must be a declared push authority
/// (`CONTROLLERLESS_PUSH_AUTHORITIES`) or a rostered test fixture
/// (`CONTROLLERLESS_FIXTURE_AUTHORITIES`), and each rostered fixture `fn` must
/// hold exactly its declared count of occupancies.
///
/// No **production** occupancy exists before parent-charter 3c, so the arm's
/// verdict on a production push is witnessed by planted input:
/// `planted_inputs_discriminate_every_arm` runs the same
/// `push_occupancies_in_source` detector and the same `push_occupancy_class`
/// decision this arm runs, at least one plant per class, beside the rostered
/// fixtures the real walk finds. Without those plants nothing here would show that
/// a production push reds, and the assertion below could pass with its predicate
/// inverted. It reds in
/// **parent-charter 3c itself**, at build/test time
/// — which is the gap it exists to close, because the roster's own arms fire on
/// roster GROWTH (phase 1 or phase 3) and never in 3c, leaving 3c with
/// discoverability rather than a mechanism.
///
/// The residuals, named: a non-test item placed after a file's last
/// `#[cfg(test)]` passes the line guard (fail-open).
/// `phase-ai/src/tactical_gate.rs` carries a `#[cfg(test)]` item above its
/// file-end test module, and under the last-attribute rule a fixture in that
/// earlier `#[cfg(test)]` item is refused (fail-closed), so the fail-open an
/// any-attribute guard would have there is not open. A call spelled without the
/// `StackEntry::` path (for example `Self::combat_damage(` inside the impl) is
/// outside the needle, the existing novel-spelling residual. A test-only file
/// with no `#[cfg(test)]` of its own (its module gated at its `mod` declaration
/// in another file) has no line after one, so a fixture there is refused
/// (fail-closed). Occupancies are counted per line, so a second call added on a
/// line that already holds one does not move a rostered `fn`'s count (fail-open).
#[test]
fn no_undeclared_controllerless_push_authority() {
    let census = walk_census();
    let mut failures = Vec::new();
    for occ in &census.push_occupancies {
        let class = push_occupancy_class(
            occ,
            CONTROLLERLESS_PUSH_AUTHORITIES,
            CONTROLLERLESS_FIXTURE_AUTHORITIES,
        );
        if class == PushOccupancyClass::Undeclared {
            failures.push(format!(
                "{}:{} — undeclared occupancy of `{}` (neither a declared authority nor a \
                 rostered test fixture). \
                 Parent-charter 3c is the phase that lands the first production push of a \
                 controllerless object, and it MUST revisit every FIVE_P_ROSTER site — \
                 re-warranting, widening or refusing each — BEFORE it lands. Landing 3c with a \
                 non-empty, unrevisited roster is a defect in 3c, not a deferral.",
                occ.file, occ.line, occ.needle
            ));
        }
    }
    for mismatch in
        fixture_count_mismatches(&census.push_occupancies, CONTROLLERLESS_FIXTURE_AUTHORITIES)
    {
        failures.push(format!(
            "{} — {} occupancies of the constructor observed, {} declared in \
             CONTROLLERLESS_FIXTURE_AUTHORITIES. A rostered fixture holds exactly its \
             declared count; re-measure and re-declare the row, or remove the extra call.",
            mismatch.site, mismatch.observed, mismatch.declared
        ));
    }
    for file in rosters_sharing_a_file(
        CONTROLLERLESS_PUSH_AUTHORITIES,
        CONTROLLERLESS_FIXTURE_AUTHORITIES,
    ) {
        failures.push(format!(
            "{file} — named by both CONTROLLERLESS_PUSH_AUTHORITIES and \
             CONTROLLERLESS_FIXTURE_AUTHORITIES. The rosters must be disjoint: a production \
             push authority is never admitted as a test fixture."
        ));
    }
    assert!(
        failures.is_empty(),
        "UNDECLARED CONTROLLERLESS PUSH:\n  {}",
        failures.join("\n  ")
    );
}

/// V-28 — EVERY LINE-KEYED CONSTANT'S STORED COORDINATE IS REGENERABLE: it is
/// re-derived from its own `file` plus the shape its own prose `reason` declares,
/// rather than trusted as a numeral.
///
/// THIS IS WHAT CLOSES THE FAIL-OPEN TAIL OF THE SYMBOL-KEYED RE-KEY DEFERRAL,
/// and therefore what makes that deferral admissible at all. The census declines
/// to re-key these constants on symbols because that needs type information a
/// source census does not have — a genuine design blocker — but a deferred
/// fail-open would not be admissible by this phase's own rule. Without this arm a
/// drifted coordinate is invisible: an edit ABOVE a stored line moves a DIFFERENT
/// site into an adjudication written for another one, the exemption inherits it,
/// and every other arm stays green.
///
/// Keyed on the CONSTANTS by the line-keyed rule (see `line_keyed_entries`), so a
/// new entry in any of the three is covered on arrival, and it asserts NO
/// cardinality. Its paired positive and its three hostile legs are planted in
/// `planted_inputs_discriminate_every_arm` over this same predicate — a
/// correctly-stored coordinate must PASS, or the arm is satisfied by a predicate
/// that reds every entry.
#[test]
fn every_line_keyed_coordinate_still_matches_its_reason() {
    let mut failures = Vec::new();
    let mut sources: BTreeMap<String, String> = BTreeMap::new();
    let mut examined = 0usize;
    for (constant, file, line, reason) in line_keyed_entries() {
        // THE PER-ENTRY STEP IS `line_keyed_entry_outcome`'S, at module scope, so
        // this walk and the planted legs cannot disagree about what one entry
        // concludes. Only the source ACQUISITION stays here, that being the half
        // a plant cannot share: read once per stored file, and `None` — passed on
        // as the one input that yields `UnresolvedFile` — exactly when the stored
        // path is outside every walked root.
        let resolved = resolve_rel(file);
        let src: Option<&str> = match &resolved {
            Some(path) => Some(
                sources
                    .entry(file.to_string())
                    .or_insert_with(|| {
                        std::fs::read_to_string(path)
                            .unwrap_or_else(|e| panic!("read {path:?}: {e}"))
                    })
                    .as_str(),
            ),
            None => None,
        };
        let outcome = line_keyed_entry_outcome(src, line, reason);
        if outcome.examined() {
            examined += 1;
        }
        // RENDERED PER VARIANT, exhaustively, so a fourth outcome cannot be added
        // without deciding what it reads as.
        match outcome {
            LineKeyedOutcome::Matches => {}
            LineKeyedOutcome::Drifted(why) => {
                failures.push(format!("{constant}: {file}:{line} — {why}"));
            }
            LineKeyedOutcome::UnresolvedFile => failures.push(format!(
                "{constant}: stored file `{file}` resolves to no walked root — a stored \
                 path the walk cannot reach is a coordinate nothing can regenerate"
            )),
        }
    }
    // REACH-GUARD, mandatory and the whole of this arm's non-vacuity: an arm that
    // resolved NO constants would be green and indistinguishable from a correct
    // one, which is this run's single most-repeated failure mode. No FLOOR is
    // asserted beyond non-zero, because a cardinality floor would contradict the
    // "a zero-entry constant is a valid declared outcome" rule the roster arms
    // carry.
    assert!(
        examined > 0,
        "reach-guard: this arm examined ZERO line-keyed entries. A zero here is an \
         instrument that never fired, not a clean tree."
    );
    assert!(
        failures.is_empty(),
        "LINE-KEYED COORDINATE DRIFT — a stored coordinate whose line no longer matches \
         its reason is a PHASE-1 ESCAPE:\n  {}",
        failures.join("\n  ")
    );
}

/// V-30 — BUCKET (a) IS EMPTY OF *UNDECLARED* MEMBERS.
///
/// Bucket (a) is the raw occupancies of the governed field that survive inside
/// inline `#[cfg(test)]` modules in walked `src/` roots — which this module's
/// header declares IN the population while the reader key, being keyed on CALL
/// spellings — identifiers immediately followed by `(`, with a leading dot
/// required by only SOME of the needles — is blind to them by construction (see
/// the reader-key blindness residual above).
///
/// **WHAT THE SEVEN ARE, AND WHAT THEY ARE NOT.** This arm pins SEVEN: the
/// routed occurrences plus the declarations, summed. **The SUM is what is
/// pinned; the SPLIT is not, and must not be restated as a pair of figures** —
/// before phase 1's routing round it was four routed and three declared, and
/// phase 1 then routed all three declared instruments, making it seven routed
/// and none declared with the sum unmoved; phase 3-ii-a respelled those three
/// without moving the split. That is the pair of lists working as designed.
/// That seven is the size of phase 1's own ROUTING-PASS BOOKKEEPING — the sites
/// the pass encountered in inline test modules and decided about — and it is
/// **not** the cardinality of the class the sentence above describes. **Read as
/// that cardinality, the seven is wrong about the MAGNITUDE and wrong about the
/// ROOT** — a planner who sizes its own work from it under-reads both — and the
/// measurements below are what say so:
///
/// * Narrowed to the governed field by THIS CENSUS'S OWN receiver rule — the
///   `entry`/`top`/`stack_entry` whitelist plus `raw_write_occurrences`'s
///   index/chain conjunct. (That conjunct belongs to `raw_write_occurrences`
///   ALONE. `defining_module_occurrences` is the whitelist plus `self`, and
///   nothing else; the two functions do **not** share the index/chain rule. Said
///   explicitly because a reader who merges the two rules mis-attributes every
///   figure in this bullet — they were produced by the rule as described here and
///   never by that function.) So narrowed, the class
///   held **28** members at phase 1's base — **12 of them in `engine/src`**,
///   16 in `phase-ai/src` — so the root is wrong too, not only the count: this is
///   not a `phase-ai`-only class. At a phase-1 candidate the same rule finds
///   **1**.
/// * That 28 is itself a **LOWER BOUND**, and the demonstration is this bucket's
///   own membership: the receiver rule found only ONE of the three coordinates
///   `BUCKET_A_DECLARED` held before phase 1 routed them, missing both
///   `Some(announcement.controller)` sites because `announcement` is not a
///   whitelisted receiver name. Recall **1 of 3** against a known population —
///   which is the header's "receiver-spelling recall is not measured" residual,
///   shown rather than asserted. **Anchored to the base, and it does not expire
///   when the register empties:** phase 1 has since routed all three, but a
///   recall figure is a property of the RULE against a known population, not of
///   the list that named it.
/// * Receiver-agnostic, the field token occupies **1341** such lines at phase 1's
///   base and **1308** at a phase-1 candidate. The true governed subset lies
///   between that and the 28, and NO instrument in this file resolves it —
///   deciding it needs the receiver's TYPE, which is precisely why the header
///   considered and refused a fourth field-token key (bare-token dominance by
///   receivers this run does not touch).
///
/// So: this arm holds BOTH halves of the union — the routed spellings at their
/// measured occupancies and the declarations' count — because "declare all
/// seven" is the degenerate reading the paired positive exists to refuse: a
/// declaration is a RECORD, not a closure, and routing is the better outcome
/// wherever it destroys nothing. **Which way the union splits is the phase's
/// result, not this arm's pin**, and at this base it is all-routed. The seven is
/// a bookkeeping total and the arm's own `assert_eq!` says so; it is not a claim
/// about how many raw occupancies exist anywhere.
///
/// V-28 above keeps each declared entry honest against its own coordinate; the
/// two rows are a PAIR and neither substitutes for the other. **With
/// `BUCKET_A_DECLARED` empty at this base, V-28's limb over THIS constant is
/// vacuous and that is declared rather than left to be noticed** — V-28's own
/// non-vacuity comes from its `examined > 0` reach-guard, which the other two
/// line-keyed constants satisfy, and the honesty of a routed member is carried
/// by the paired positive below instead, keyed on the spelling.
///
/// **THE CONDITION'S DIRECTION, because the arm's name invites a wider reading
/// than it earns:** "empty of undeclared members" is pinned against the bucket
/// MEASURED AT THIS BASE, not against the tree. This arm detects shrinkage and
/// de-routing; it does NOT detect a NEW raw occupancy appearing in some other
/// inline test module, because nothing here measures raw occupancies — see the
/// note at the accounting assertion and the header's fail-OPEN reader-key
/// blindness residual, which is what carries growth and names, per MODULE rather
/// than per root, the phase that closes it.
#[test]
fn bucket_a_is_empty_of_undeclared_members() {
    let mut failures = Vec::new();

    // THE MANDATORY PAIRED POSITIVE: each routed member carries the accessor or
    // the write authority at its measured occupancy.
    let mut routed_total = 0usize;
    for (file, spelling, expected) in BUCKET_A_ROUTED {
        let path = resolve_rel(file).unwrap_or_else(|| panic!("resolve {file}"));
        let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
        let found = src
            .lines()
            .filter(|line| code(line).contains(spelling))
            .count();
        routed_total += found;
        if found != *expected {
            failures.push(format!(
                "{file} — `{spelling}` occurs {found} times, {expected} expected. A routed \
                 bucket-(a) member that lost its accessor is an UNDECLARED member, which \
                 is exactly the condition this arm states."
            ));
        }
    }

    // HOSTILE 1, AND THE ROW MUST NOT DEMAND ITS ROUTING. The routed write's
    // sibling — THE NEXT STATEMENT AFTER IT, and the one whose trimmed code is
    // the `.controller = P1;` spelling this arm counts just below — assigns a
    // `GameObject`'s same-named field: a DIFFERENT type's field, outside this
    // phase's governed class entirely, and it STAYS RAW. Named by the SPELLING
    // THIS ARM ASSERTS and by statement order, never by a line distance: the
    // earlier wording said "two lines below", which was a figure no assertion
    // here pinned, which the in-code comment standing between the two writes
    // had already falsified, and which `rustfmt` could falsify again at any
    // time since it owns line boundaries. Reformulated rather than re-snapshotted
    // for that reason — a refreshed distance is the same defect one edit later.
    // Pinned in BOTH directions by one count: route the sibling and this drops
    // to 0; un-route the `StackEntry` write and it rises to 2.
    let tg = resolve_rel("phase-ai/src/tactical_gate.rs").expect("resolve tactical_gate");
    let tg_src = std::fs::read_to_string(&tg).unwrap_or_else(|e| panic!("read {tg:?}: {e}"));
    let raw_siblings = tg_src
        .lines()
        .filter(|line| code(line).trim() == ".controller = P1;")
        .count();
    assert_eq!(
        raw_siblings, 1,
        "the routed write's `GameObject` sibling must remain RAW (a different type's \
         field is outside this phase's class), and the `StackEntry` write beside it must \
         stay routed. Found {raw_siblings} raw `.controller = P1;` lines, expected 1."
    );

    // THE CONDITION ITSELF, STATED AS WHAT THIS ARM ACTUALLY PINS AND NOT WIDER.
    // The two terms below are a measurement of ROUTING and a constant: `routed_total`
    // is the sum of EVERY `BUCKET_A_ROUTED` member's occupancy AS COUNTED IN THE TREE
    // by the loop above — one term per member, at whatever cardinality that constant
    // then holds — and the second term is `BUCKET_A_DECLARED.len()`. ONLY THEIR SUM IS
    // NAMED HERE, AND IT IS NAMED BY THE `assert_eq!` BELOW RATHER THAN BY THIS
    // COMMENT, so editing `BUCKET_A_ROUTED` — adding a member, re-splitting an
    // occupancy, or moving a site between the two lists — REDS THIS ARM rather than
    // falsifying a sentence. The SPLIT is the phase's result and is deliberately not
    // restated as a pair of figures, which is both `BUCKET_A_ROUTED`'s own stated rule
    // ("keyed on the SPELLING and its measured occupancy, never on a line") and this
    // arm's rustdoc. An earlier draft of this sentence restated it anyway, and BOTH of
    // its figures were false at the commit that introduced them — inside the arm built
    // to prevent exactly that. A PER-LIST FIGURE IN A COMMENT THAT NOTHING ASSERTS IS
    // THE DEFECT, NOT ITS WORDING. Neither term is a measurement of
    // raw occupancies anywhere, so this arm CANNOT SEE A NEW ONE — the reader key
    // is `READER_NEEDLES`-only, `raw_write_occurrences` finds assignments rather
    // than reads, and `defining_module_occurrences` is scoped to the declaring
    // file. GROWTH IS THEREFORE FAIL-**OPEN** HERE, and the residual that carries
    // it is this module's header bullet "THE READER KEY'S BLINDNESS TO A RAW FIELD
    // READ IN AN INLINE `#[cfg(test)]` MODULE" — the SINGLE AUTHORITY for that
    // residual's phase attribution, whose rule and `rustc` measurement live in its
    // sub-clause "THE DISCRIMINATOR IS SAME-MODULE-OR-DESCENDANT, NOT SAME-CRATE".
    // DELIBERATELY NOT RESTATED HERE: an earlier draft of this sentence carried a
    // second copy of that attribution as a split by ROOT, and the header now
    // records the root-level split as FALSE — field privacy is module-scoped, so
    // the attribution splits per MODULE and no root resolves it. A second copy of
    // a rule that already has an owner is a second thing to go stale, which is
    // why this sentence points instead of restating.
    // A fourth, field-token key would detect growth; the header
    // considered and refused one with a measured reason (bare-token dominance),
    // and this arm does not reopen that. What it IS fail-closed on is the other
    // direction: shrinkage.
    assert_eq!(
        routed_total + BUCKET_A_DECLARED.len(),
        7,
        "BUCKET (a) ACCOUNTING: {routed_total} routed + {} declared != the 7 sites this \
         phase's ROUTING PASS recorded in inline test modules. (Seven is that \
         bookkeeping total, NOT the number of such raw occupancies in the tree — by \
         this census's own receiver rule the class held 28 at the phase base, 12 of \
         them in `engine/src`, and that is a lower bound. See this arm's rustdoc.) \
         This arm pins exactly three things — the \
         routed spellings are still routed at their measured occupancies, every \
         declaration that EXISTS still exists (none do at this base, phase 1 having \
         routed all three), and their sum is still 7 — so what it reds on is \
         SHRINKAGE: a routed member that lost its accessor, or a declaration that was \
         deleted, leaving a known raw read with no record. GROWTH IS NOT DETECTED HERE \
         AND THIS ARM DOES NOT CLAIM TO DETECT IT (see the reader-key blindness \
         residual in this module's header, direction fail-OPEN); a sum above 7 means a \
         routed spelling multiplied, which is a phase-1 escape reported the same way.",
        BUCKET_A_DECLARED.len()
    );

    assert!(
        failures.is_empty(),
        "BUCKET-(a) DEFECTS:\n  {}",
        failures.join("\n  ")
    );
}

// ---------------------------------------------------------------------------
// The planted-input discrimination test
// ---------------------------------------------------------------------------

/// THE DISCRIMINATION ARMS, all over ONE planted fixture in ONE invocation.
///
/// SYNTHETIC INPUT BY NECESSITY, not by preference: every arm below asserts a
/// property that the real tree satisfies, so a repo-scanning assertion for it is
/// vacuous BY CONSTRUCTION. Only planted input separates the predicate from a
/// predicate that always passes.
///
/// The needles are **assembled at runtime** so this census cannot count its own
/// text — the same reason `loop_shortcut_offer_writer_census::anchor()` does it.
///
/// **One fixture, one invocation, and that is a REQUIREMENT rather than an
/// implementation convenience.** The mandatory paired positive — a DECLARED
/// `5-P` tag on a roster site must PASS — is non-vacuous only because
/// non-detection of the planted member reds through the orphan arm instead. Two
/// arms evaluated over two separate fixtures cannot witness each other, so the
/// interlock would be lost and the positive would once again be satisfiable by a
/// census that never saw the member at all.
#[test]
fn planted_inputs_discriminate_every_arm() {
    let dot = ".";
    let reader = format!("{dot}by_default_controller()");
    let ctrl = format!("{} CTRL", "//");

    // ---- M1: an unclassified addition reds, and it does not ask what the new
    // site's SHAPE is, so a spelling nobody has thought of reds on arrival.
    let m1 = format!("    let x = entry{reader};\n");
    let (members, _) = members_in_file("planted.rs", &m1, &[Key::Read]);
    assert_eq!(members.len(), 1, "M1: the planted member must be FOUND");
    assert!(members[0].tag.is_none(), "M1: and must red as unclassified");

    // ---- paired positive: the same member WITH a valid tag passes.
    let ok = format!("    {ctrl} read 1a | absence=false | seat\n    let x = entry{reader};\n");
    let (members, orphans) = members_in_file("planted.rs", &ok, &[Key::Read]);
    assert_eq!(members.len(), 1);
    assert!(members[0].tag.is_some(), "a tagged member must PASS");
    assert!(orphans.is_empty(), "and its tag must not be an orphan");

    // ---- M2: deleting an existing tag while leaving the read reds. Same
    // detection path as M1, which is the point: no count, no anchor.
    let m2 = format!("    let x = entry{reader};\n");
    let (members, _) = members_in_file("planted.rs", &m2, &[Key::Read]);
    assert!(members[0].tag.is_none(), "M2: a detagged member reds");

    // ---- M3: one unclassified added and one classified removed IN THE SAME
    // FILE, so an exact per-file multiset is unmoved. THERE IS NO MULTISET: the
    // added member has no tag ⇒ red, regardless of what was removed.
    let m3 = format!(
        "    {ctrl} read 1a | absence=false | seat\n    let a = entry{reader};\n    let b = top{reader};\n"
    );
    let (members, _) = members_in_file("planted.rs", &m3, &[Key::Read]);
    assert_eq!(members.len(), 2, "M3: both members found");
    assert_eq!(
        members.iter().filter(|m| m.tag.is_none()).count(),
        1,
        "M3: the untagged one reds even though the per-file COUNT is unchanged"
    );

    // ---- the window's upper edge: a tag on the line immediately above COUNTS.
    let upper = format!("    {ctrl} read 1a | absence=false | seat\n    let x = entry{reader};\n");
    let (members, _) = members_in_file("planted.rs", &upper, &[Key::Read]);
    assert!(members[0].tag.is_some(), "window: one line above COUNTS");

    // ---- a LONE tag line two lines above must NOT count — the window is
    // exactly two lines, measured from the tag block's LAST line, and is
    // asserted at BOTH edges.
    let lone = format!("    {ctrl} read 1a | absence=false | seat\n\n    let x = entry{reader};\n");
    let (members, orphans) = members_in_file("planted.rs", &lone, &[Key::Read]);
    assert!(
        members[0].tag.is_none(),
        "window: a LONE tag two lines above must NOT count"
    );
    assert_eq!(orphans.len(), 1, "and it must red as an ORPHAN");

    // ---- a CONTIGUOUS `//` block whose keyed head is three or more lines above
    // its member, while its LAST line is immediately above it, must COUNT.
    // Without this clause every multi-line tag in the phase — including the
    // required `5-P` spelling, whose tag must name a roster entry AND state the
    // no-push precondition — reds as unclassified, which is a FALSE RED.
    let block = format!(
        "    {ctrl} read 5-P | absence=n/a | warrant: FIVE_P_ROSTER[0]\n    // continued prose\n    // more prose, still the same block\n    let x = entry{reader};\n"
    );
    let (members, orphans) = members_in_file("planted.rs", &block, &[Key::Read]);
    assert!(
        members[0].tag.is_some(),
        "contiguous block: a keyed head 3 lines up with its LAST line adjacent must COUNT"
    );
    assert!(orphans.is_empty());

    // ---- an ORPHAN tag: a tag whose member has gone.
    let orphan = format!("    {ctrl} read 1a | absence=false | seat\n    let y = 1;\n");
    let (members, orphans) = members_in_file("planted.rs", &orphan, &[Key::Read]);
    assert!(members.is_empty());
    assert_eq!(orphans.len(), 1, "a tag with no member reds as an orphan");

    // ---- THE FOUR TERM-5 SHAPES, PLANTED AGAINST THE REAL VERDICT. THE DEFECT
    // THESE LEGS NOW CATCH, AND DID NOT BEFORE: this group used to assert
    // `contains` properties of strings the test had just built
    // (`bare5.contains("CTRL read 5")`), which witnesses the FIXTURE and never
    // the predicate — so the term-5 arm's verdict had no planted leg at all
    // while its verdict lived in the arm body. The verdict now lives at module
    // scope (`term_5_head_defects`) and every leg below goes through it, through
    // `Tag::heads`, and through `tag_warrant`, exactly as the real arm does.
    let roster: BTreeSet<&str> = FIVE_P_ROSTER.iter().map(|(s, _)| *s).collect();
    let declared_5p = "engine/src/game/stack.rs::resolving_object_controller";
    let undeclared_5p = "engine/src/game/layers.rs::derive_layer_characteristics";
    let planted_tag = |text: String| Tag {
        end_line: 10,
        text,
        trailing: false,
    };

    // (1) a term-5 tag naming NEITHER warrant kind reds. The bare `5` stays in
    // the alphabet deliberately, so such a tag is RECOGNISED as a term-5 tag and
    // reds with that message rather than as a malformed tag.
    let bare5 = planted_tag(format!("{ctrl} read 5 | absence=n/a | warrant: something"));
    assert_eq!(
        term_5_tag_defects(&bare5, declared_5p, &roster),
        vec![Term5Defect::NoWarrantKind],
        "a term-5 tag naming neither kind must red as exactly that, not as a malformed tag"
    );

    // (2) a `5-K` tag naming no guarding construct, and (3) one carrying no
    // admitted kind set. Each is asserted ALONE, so neither leg can be satisfied
    // by the other's defect.
    let k_no_construct = planted_tag(format!(
        "{ctrl} read 5-K | absence=n/a | Admitted kind set: {{Spell}}"
    ));
    assert_eq!(
        term_5_tag_defects(&k_no_construct, declared_5p, &roster),
        vec![Term5Defect::KindNamesNoConstruct],
        "a `5-K` tag naming no guarding construct must red, and only for that"
    );
    let k_no_kinds = planted_tag(format!("{ctrl} read 5-K | absence=n/a | warrant: a guard"));
    assert_eq!(
        term_5_tag_defects(&k_no_kinds, declared_5p, &roster),
        vec![Term5Defect::KindNamesNoAdmittedKinds],
        "a `5-K` tag with no `Admitted kind set: {{…}}` must red, and only for that"
    );

    // (4) an UNDECLARED `5-P` tag — one whose site the roster does not carry —
    // reds, PAIRED against a DECLARED one, which must PASS. Without the paired
    // positive the arm is satisfied by a predicate that reds EVERY `5-P` tag,
    // and nothing is unblocked.
    let p_declared = planted_tag(format!(
        "{ctrl} read 5-P | absence=n/a | warrant: the phase order; parent-charter 3c re-adjudicates"
    ));
    assert_eq!(
        term_5_tag_defects(&p_declared, undeclared_5p, &roster),
        vec![Term5Defect::PhaseOrderingUndeclared],
        "a `5-P` tag at a site the roster does not carry must red as UNDECLARED"
    );
    assert!(
        term_5_tag_defects(&p_declared, declared_5p, &roster).is_empty(),
        "THE MANDATORY PAIRED POSITIVE: the same tag at the DECLARED roster site must PASS, \
         or the limb is satisfied by a predicate that reds every `5-P` tag"
    );
    // and the 3c precondition is its own independent leg.
    let p_no_3c = planted_tag(format!(
        "{ctrl} read 5-P | absence=n/a | warrant: the phase order"
    ));
    assert_eq!(
        term_5_tag_defects(&p_no_3c, declared_5p, &roster),
        vec![Term5Defect::PhaseOrderingOmits3c],
        "a `5-P` tag not stating the no-push precondition must red, and only for that"
    );

    // THE SECOND MANDATORY PAIRED POSITIVE: a well-formed `5-K` tag, and a head
    // of a DIFFERENT term, must both carry no term-5 defect — or every leg above
    // is satisfied by a verdict that reds everything it is shown.
    let k_ok = planted_tag(format!(
        "{ctrl} read 5-K | absence=n/a | warrant: a guard | Admitted kind set: {{Spell}}"
    ));
    assert!(
        term_5_tag_defects(&k_ok, declared_5p, &roster).is_empty(),
        "a well-formed `5-K` tag must PASS"
    );
    let not_term_5 = planted_tag(format!("{ctrl} read 1a | absence=false | seat"));
    assert!(
        term_5_tag_defects(&not_term_5, declared_5p, &roster).is_empty(),
        "a head of another term is not this verdict's subject at all"
    );

    // ---- A MERGED RUN IS JUDGED HEAD BY HEAD, AND THIS LEG IS WHAT MAKES THAT
    // CHECKABLE. The defect it catches: a grammar arm reading the MERGED text,
    // under which the malformed `5-K` head below is satisfied by the term-1a
    // head's `Admitted kind set:` text and the arm reports green. Read per head
    // it reds, and it reds for the `5-K` head's OWN omission.
    let merged_grammar = planted_tag(format!(
        "{ctrl} read 5-K | absence=n/a | warrant: a guard \
         {ctrl} read 1a | absence=false | Admitted kind set: {{Spell}}"
    ));
    assert_eq!(
        term_5_tag_defects(&merged_grammar, declared_5p, &roster),
        vec![Term5Defect::KindNamesNoAdmittedKinds],
        "per head: the `5-K` head's own omission reds even though a NEIGHBOURING head carries \
         the missing segment"
    );
    assert!(
        term_5_head_defects(merged_grammar.nearest_head(), declared_5p, &roster).is_empty(),
        "witness: keyed to the NEAREST head alone the malformed `5-K` head is never inspected \
         at all — the opposite fail-open, and the reason the grammar arms take `heads`"
    );
    assert!(
        term_5_head_defects(&merged_grammar.text, declared_5p, &roster).is_empty(),
        "witness: read over the MERGED run the same head passes on its neighbour's text — the \
         divergence this narrowing closes"
    );

    // ---- a zero-cardinality roster is a VALID declared outcome, and this leg
    // EXERCISES that rather than asserting `EMPTY.is_empty()` — a tautology
    // about a local constant, the same fixture-string shape the four legs above
    // replaced. Against an empty roster a non-`5-P` head still carries no
    // defect, so the roster arms cannot be satisfied by a cardinality FLOOR;
    // and a `5-P` head reds as UNDECLARED, so a zero roster is a valid outcome
    // exactly while nothing claims membership in it.
    const EMPTY: &[(&str, &str)] = &[];
    let empty_roster: BTreeSet<&str> = EMPTY.iter().map(|(s, _)| *s).collect();
    assert!(
        term_5_tag_defects(&k_ok, declared_5p, &empty_roster).is_empty(),
        "a zero roster is a valid declared outcome: a non-`5-P` tag is unaffected by it"
    );
    assert_eq!(
        term_5_tag_defects(&p_declared, declared_5p, &empty_roster),
        vec![Term5Defect::PhaseOrderingUndeclared],
        "and a `5-P` tag against a zero roster reds as UNDECLARED, so the outcome is valid \
         only while no site claims membership"
    );

    // ---- THE TWO TERM-6 CLOSURE LIMBS, PAIRED AND AT PARITY. THE DEFECT THIS
    // PLANT CATCHES: a closed-four arm that checks `READER_NEEDLES` only inside
    // its `delegated` branch while its failure message claims "this limb is as
    // strict as `keyed`'s". A `keyed` tag naming ANY destination then passes and
    // the arm asserts a parity it does not test. Both limbs are one helper, and
    // this plant is what makes that parity checkable rather than claimed.
    //
    // EVERY FIXTURE BELOW IS SPELLED AT ITS OWN MEMBER'S CANONICAL ANCHOR, via
    // the SAME `declaration_anchor` the predicate uses — derived rather than
    // hard-coded, against a second defect shape: a fixture set that spells every
    // shape as `closure shape `{shape}(…)``, `delegated` included when its
    // canonical anchor is `CLOSURE: `, ENCODES position-insensitivity as correct
    // and no leg in it can witness the gap. Deriving the anchor is what stops
    // this set from re-encoding a second notion of the rule.
    for shape in ["keyed", "delegated"] {
        let anchor = declaration_anchor(shape);
        // (i) a tag whose NAMED target is absent from the reader key must RED,
        // because its consumers are then not population members and the closure
        // discharges nothing.
        let absent = format!("{ctrl} read 6 | absence=n/a | {anchor}`{shape}(no_such_reader)`");
        assert!(
            named_target_joins_reader_key(&absent, shape).is_err(),
            "{shape}: a target absent from READER_NEEDLES must RED"
        );
        // (ii) THE PAIRED POSITIVE: a correctly-named target must PASS, or the
        // limb is satisfied by a predicate that reds every tag of this shape and
        // the real sites are false reds.
        let present =
            format!("{ctrl} read 6 | absence=n/a | {anchor}`{shape}(stack_object_controller)`");
        assert_eq!(
            named_target_joins_reader_key(&present, shape),
            Ok(true),
            "{shape}: a target that IS in READER_NEEDLES must PASS — the mandatory \
             paired positive"
        );
        // (iii) naming the shape but NO target must red rather than silently
        // pass as "shape not declared".
        let unnamed = format!("{ctrl} read 6 | absence=n/a | {anchor}`{shape}`");
        assert!(
            named_target_joins_reader_key(&unnamed, shape).is_err(),
            "{shape}: declaring the shape and naming no target must RED"
        );
        // (iv) a tag of the OTHER shape family must report "not declared" rather
        // than red — this is what keeps the two limbs independent.
        let other = format!("{ctrl} read 6 | absence=n/a | closure shape `terminal`");
        assert_eq!(
            named_target_joins_reader_key(&other, shape),
            Ok(false),
            "{shape}: a `terminal` tag declares neither limb's shape"
        );
        // (v) THE WIDTH TIGHTENING'S OWN PAIRED NEGATIVE, and the ONLY leg that
        // discriminates it: a name that is a PROPER SUBSTRING of a needle but
        // not an identifier in it must RED. `controller` is a substring of
        // `.by_default_controller(` and of three more needles, so under a
        // substring join this tag PASSES while naming no reader at all. Legs
        // (i)-(iv) are all satisfied by the substring join as well as by the
        // full-width one, so none of them can witness the narrowing; this one
        // can, which is what makes the narrowing admissible rather than untested.
        let substring = format!("{ctrl} read 6 | absence=n/a | {anchor}`{shape}(controller)`");
        assert!(
            named_target_joins_reader_key(&substring, shape).is_err(),
            "{shape}: a PROPER SUBSTRING of a needle names no reader and must RED"
        );
        // (vi) THE POSITION TIGHTENING'S OWN PAIRED NEGATIVE — a leg none of
        // (i)-(v) can stand in for, because all five spell the fixture AT the
        // anchor. A `{shape}(valid_reader)` naming a REAL needle but occurring
        // only in PROSE, away from any anchor, declares nothing and must report
        // "not declared"; position-blind it returned `Ok(true)` and the tag
        // passed the closed-four arm having declared no disposition at all. The
        // fixture is the real explanatory shape: a term-6 tag is entitled to name
        // the limb it does NOT take, and the one real `delegated` site does
        // exactly that.
        let prose = format!(
            "{ctrl} read 6 | absence=n/a | → a seat. `{shape}(stack_object_controller)` \
             would NOT hold here, because nothing re-exports the Option"
        );
        assert_eq!(
            named_target_joins_reader_key(&prose, shape),
            Ok(false),
            "{shape}: a parenthesised mention AWAY FROM THE ANCHOR declares nothing — \
             the only leg that discriminates declaration-position keying from the \
             position-blind `split` it replaced"
        );
        // and the arm's third limb must then find nothing either, so the tag
        // REDS rather than passing silently. Both halves are needed: `Ok(false)`
        // alone is also what a tag with no mention at all returns.
        assert_eq!(
            declared_closure_shape(&prose),
            None,
            "{shape}: …and with no shape at declaration position either, the arm reds"
        );
        // (vii) THE JOINER'S `// ` MARKER MUST NOT BREAK A CANONICAL TAG. This is
        // the mandatory paired POSITIVE for the continuation normalisation, and it
        // is not hypothetical: MEASURED at this base, two of the three real
        // `keyed` tags (`game/derived_views.rs`, `game/stack.rs`) wrap between
        // `shape ` and their backtick, so `tags_in_source` hands the predicate
        // exactly this shape. Without the skip they are false reds.
        let wrapped = format!(
            "{ctrl} read 6 | absence=n/a | closure {anchor}// `{shape}(stack_object_controller)`"
        );
        assert_eq!(
            named_target_joins_reader_key(&wrapped, shape),
            Ok(true),
            "{shape}: a declaration separated from its anchor by the joiner's `// ` \
             marker is still a declaration — the shape two real tags actually have"
        );
    }
    // (viii) `delegated` IN `shape ` POSITION IS REFUSED, which is the
    // closed-four's three-shapes-plus-one-precondition structure made MECHANICAL
    // rather than left as a comment on `SHAPES`. Promoting `delegated` to a
    // fourth shape is the one spelling the disposition set is closed against;
    // position-blind, this fixture returned `Ok(true)` and the tag was admitted.
    let delegated_as_shape = format!(
        "{ctrl} read 6 | absence=n/a | closure shape `delegated(stack_object_controller)`, \
         indexed to stack objects"
    );
    assert_eq!(
        named_target_joins_reader_key(&delegated_as_shape, "delegated"),
        Ok(false),
        "`delegated` is NOT a fourth shape: spelled after `shape ` it declares nothing, \
         because its canonical anchor is `CLOSURE: `"
    );
    assert_eq!(
        declared_closure_shape(&delegated_as_shape),
        None,
        "…and `SHAPES` does not carry it in either spelling, so the arm REDS — the \
         absence in that list and this anchor asymmetry are one decision"
    );
    // and the three REAL `keyed` sites each name a destination that is in the
    // key, so the limb is green on landing BECAUSE the sites were re-tagged to
    // name their destinations — not because the limb is toothless. ROUTED THROUGH
    // `named_target_joins_reader_key` rather than re-spelling the membership test
    // here: two spellings of one predicate is the duplication CLAUDE.md's
    // building-block rule refuses, and the loose one was the copy guarding the
    // real destinations, so tightening only the helper would have left the file
    // carrying two definitions of "joins the reader key" with the loose one live.
    //
    // SPELLED AT THE ANCHOR, and that correction matters: this leg used to pass a
    // BARE `keyed({named})` with no `shape ` token anywhere, so it asserted
    // `Ok(true)` of a string that declares nothing at all. It therefore certified
    // the position-insensitivity as correct and was the one leg that would have
    // had to change for the gap to be closed — which is exactly why a plant set
    // must be spelled the way the tree is, not the way the predicate happens to
    // accept.
    for named in [
        "stack_object_controller",
        "announcement_window_controller",
        "targeting_source_controller",
    ] {
        assert_eq!(
            named_target_joins_reader_key(&format!("closure shape `keyed({named})`"), "keyed"),
            Ok(true),
            "every destination a real `keyed` tag names must be in READER_NEEDLES: {named}"
        );
    }

    // ---- THE THIRD LIMB OF THE CLOSED FOUR, PLANTED. This leg did not and could
    // not exist while `SHAPES` and its predicate were function-local, which is how
    // a bare substring test came to sit under a failure message asserting that
    // "the set is closed at four". Legs (i)-(v) of the two named limbs above are
    // all satisfied by the substring test as well as by the declaration-position
    // one, so none of them can witness this narrowing.
    //
    // (i) THE FAIL-OPEN THIS CLOSES: `local` is a substring of `locally`, so under
    // `t.contains(s)` a term-6 tag that declares NOTHING passed with no closure
    // obligation satisfied at all.
    let prose_only = format!(
        "{ctrl} read 6 | absence=n/a | → a locally scoped `Option<PlayerId>`; meaning: None \
         means no controller is known"
    );
    assert_eq!(
        declared_closure_shape(&prose_only),
        None,
        "a shape word in PROSE ONLY must declare NO closure shape — the ONLY leg that \
         discriminates declaration-position keying from the substring test"
    );
    // (ii) THE MANDATORY PAIRED POSITIVE: the same shape DECLARED must pass, or
    // the limb is satisfied by a predicate that reds every term-6 tag and the
    // seven real sites become false reds.
    let declared_backticked =
        format!("{ctrl} read 6 | absence=n/a | closure shape `local`, both limbs discharged");
    assert_eq!(
        declared_closure_shape(&declared_backticked),
        Some("`local`"),
        "a backticked declaration AT DECLARATION POSITION must PASS — the mandatory paired \
         positive"
    );
    // (iii) the BARE spelling is a declaration too, which is what the three
    // unbackticked entries are for: three shapes, six entries.
    let declared_bare =
        format!("{ctrl} read 6 | absence=n/a | closure shape terminal, nothing re-exports it");
    assert_eq!(
        declared_closure_shape(&declared_bare),
        Some("terminal"),
        "the bare spelling is a declaration too — six entries, three shapes"
    );
    // (iv) FULL IDENTIFIER WIDTH at declaration position: a longer identifier that
    // merely STARTS with a shape word is not that shape.
    let wider = format!("{ctrl} read 6 | absence=n/a | closure shape `locally`");
    assert_eq!(
        declared_closure_shape(&wider),
        None,
        "a declaration-position word that CONTINUES the identifier is not that shape"
    );
    // (v) `delegated`'s ABSENCE FROM `SHAPES` IS LOAD-BEARING, and this is the
    // pair that holds it: a parenless `delegated` claim names no inner authority,
    // falls through the named-target limb as "not declared", and must then find
    // NOTHING in this list — so the arm reds. Were `delegated` in the list, the
    // one `delegated` spelling with nothing checkable in it would pass.
    let bare_delegated = format!("{ctrl} read 6 | absence=n/a | closure shape delegated");
    assert_eq!(
        declared_closure_shape(&bare_delegated),
        None,
        "`delegated` must NOT be in SHAPES: a parenless delegated claim has nothing \
         checkable in it"
    );
    assert_eq!(
        named_target_joins_reader_key(&bare_delegated, "delegated"),
        Ok(false),
        "and it falls through the named-target limb, so the SHAPES limb is what must red it"
    );

    // ---- (vi) AND THE SAME NORMALISATION ON THIS LIMB: a `local` declaration
    // separated from `shape ` by the joiner's `// ` marker is still a
    // declaration. This is not hypothetical in the other direction either — the
    // three real `local` tags satisfy the UN-normalised rule only because their
    // runs happen to wrap BEFORE `shape`, so without the skip this limb's verdict
    // was one re-wrap away from false-redding a canonically spelled tag.
    let wrapped_local = format!("{ctrl} read 6 | absence=n/a | closure shape // `local`");
    assert_eq!(
        declared_closure_shape(&wrapped_local),
        Some("`local`"),
        "a declaration separated from `shape ` by the joiner's `// ` marker is still a \
         declaration — without the skip, where a comment WRAPPED decided the verdict"
    );

    // ---- THE NO-TOTALING ARM'S WINDOW IS THE READER'S CHAINED EXPRESSION, NOT
    // ITS LINE. `rustfmt` splits a reader chain that exceeds the line width, and
    // the arm `continue`s past any line naming no reader needle — so a totaling
    // on the continuation line was invisible. The shape is already in the tree
    // (`ai_support/evoke.rs`'s reader sits alone, with `.is_some_and(..)` below
    // it); what makes it a live hazard is that adding an `.expect("…")` message
    // at that depth is enough to produce the split, and in phase 3 totaling an
    // absent controller into a seat is behaviourally wrong with this arm as its
    // only standing enforcement.
    //
    // THE PAIR IS THE POINT: the same plant through the LINE-LOCAL window must
    // come back clean, or this leg does not witness the widening at all.
    // Assembled at runtime, like every other fixture here, so the census cannot
    // count this file's own text as a population member.
    //
    // THE FIXTURE CARRIES ITS ENCLOSING `fn` LINE AND ITS CLOSING BRACE, and
    // that is a REQUIREMENT of the window's bound rather than decoration: the
    // scan runs to the enclosing `fn` body's close (`ChainTailLimit`), so a
    // fixture with no `fn` around it exercises `NoEnclosingFnBody` and not the
    // scan. This is the cost the standing "plants must exercise the same
    // extractor" rule imposes on a derived bound, and paying it here is why the
    // legs below are about the scan at all.
    let split_owned: Vec<String> = vec![
        "fn controls_the_stack_object(state: &GameState, object_id: &ObjectId) -> bool {"
            .to_string(),
        "    state.stack.iter().any(|entry| {".to_string(),
        "        entry.id == *object_id".to_string(),
        "            && entry".to_string(),
        format!("                {reader}"),
        format!("                {dot}unwrap_or(seat)"),
        "    })".to_string(),
        "}".to_string(),
    ];
    let split_chain: Vec<&str> = split_owned.iter().map(String::as_str).collect();
    let reader_i = 4;
    let reader_half = code(split_chain[reader_i]);
    assert!(
        READER_NEEDLES
            .iter()
            .any(|n| call_occurrences(reader_half, n) > 0),
        "reach guard: the plant's reader line must be recognised as naming a reader, \
         or the leg below is asserting over a line the arm would skip"
    );
    // REACH GUARD FOR THE BOUND ITSELF, and it is the one leg that would have
    // caught this fixture silently losing its `fn` line: the window must be
    // COMPLETE here, not limited. A fixture that reported a limit would make
    // every leg below an assertion about an empty tail.
    let split_tail = reader_chained_tail(&split_chain, reader_i);
    assert_eq!(
        split_tail.limit, None,
        "reach guard: the plant's chain end must be VISIBLE — a limited window here \
         means the fixture lost its enclosing `fn` line or its closing brace, and the \
         legs below would then be asserting over an empty tail"
    );
    assert!(
        forbidden_totaling(reader_half, "", None).is_none(),
        "THE FAIL-OPEN, WITNESSED: line-local, the split chain's `unwrap_or` is \
         invisible — the reader line's own tail is just `)`. Without this negative the \
         leg below cannot show the widening changed anything."
    );
    assert!(
        forbidden_totaling(reader_half, &split_tail.text, None).is_some(),
        "and widened to the reader's CHAINED EXPRESSION it must RED: a totaling is \
         forbidden wherever in the chain it is spelled, not only on the reader's own line"
    );
    // HOSTILE: the widening must NOT reach a SIBLING expression's totaling. A
    // reader call that ends at a `,` is complete, and the next argument's own
    // `.unwrap()` is not chained after it. This is a real shape, not an invented
    // one — `phase-ai/src/planner/mod.rs`'s two-board reach guard puts exactly
    // this pair of `assert_ne!` arguments on consecutive lines, and a depth-blind
    // forward window false-reds it (MEASURED: the one false red a `;`-terminated
    // window produced over the four roots).
    //
    // DELIBERATELY WITHOUT AN ENCLOSING `fn`, and that is a SECOND assertion
    // rather than an oversight: this chain ends on the reader's own line, so the
    // "does it continue?" question is answered BEFORE any bound is derived and
    // the absent `fn` must not matter. Reverse that ordering in
    // `reader_chained_tail` and this leg reds with `NoEnclosingFnBody` — which
    // is exactly the false red the ordering exists to prevent.
    let sib_owned: Vec<String> = vec![
        "        assert_ne!(".to_string(),
        format!("            a.stack.back().unwrap(){reader},"),
        format!("            b.stack.back().unwrap(){reader},"),
        "        );".to_string(),
    ];
    let siblings: Vec<&str> = sib_owned.iter().map(String::as_str).collect();
    let sib_half = code(siblings[1]);
    let sib_tail = reader_chained_tail(&siblings, 1);
    assert_eq!(
        sib_tail.limit, None,
        "a chain that ends on the reader's OWN line must come back COMPLETE even with no \
         enclosing `fn` in the fixture: the continuation question is asked through an \
         EMPTY window first, before any bound is derived"
    );
    assert!(
        forbidden_totaling(sib_half, &sib_tail.text, None).is_none(),
        "the window must stop at the reader's own expression boundary: a SIBLING \
         argument's `.unwrap()` is not chained after this reader and must NOT red"
    );

    // ---- THE BUDGET-FREE CHAIN-END BOUNDARY: the repair that closed this
    // module's one declared fail-open. The scan used to stop after a fixed
    // six-line budget and return the truncated tail with NO signal, so a
    // `FORBIDDEN` totaling spelled past the budget was unscanned and the arm
    // stayed GREEN. The window is now bounded by the enclosing `fn` body's close
    // and an incomplete window REDS. See `ChainTailLimit`.
    //
    // THE FIXTURE IS BUILT TO STRADDLE THE OLD BUDGET: the totaling sits on the
    // EIGHTH continuation line, so the superseded six-line window cannot reach
    // it and the derived bound can. Both windows are driven through
    // `chained_tail_within`, the SAME extractor the real arm reaches through, so
    // the pair witnesses the extractor's reach and not the plant's arithmetic.
    let long_owned: Vec<String> = vec![
        "fn ward_trigger_controller(state: &GameState, source_id: ObjectId) -> Option<PlayerId> {"
            .to_string(),
        format!("    state{reader}"),
        "        .or_else(|| {".to_string(),
        "            state".to_string(),
        "                .stack".to_string(),
        "                .iter()".to_string(),
        "                .rev()".to_string(),
        "                .find(|entry| entry.source_id == source_id)".to_string(),
        "        })".to_string(),
        format!("        {dot}unwrap_or(seat)"),
        "}".to_string(),
    ];
    let long_chain: Vec<&str> = long_owned.iter().map(String::as_str).collect();
    let long_i = 1;
    let long_half = code(long_chain[long_i]);
    assert!(
        READER_NEEDLES
            .iter()
            .any(|n| call_occurrences(long_half, n) > 0),
        "reach guard: the long chain's reader line must be recognised as naming a reader"
    );
    // (i) THE SUPERSEDED WINDOW, REPRODUCED THROUGH THE REAL EXTRACTOR: six
    // continuation lines reach neither the totaling nor the chain's end, and the
    // old code returned exactly this tail with no signal at all. The `6` is the
    // FIXTURE's geometry, named by the plant that built it — not a bound the
    // production scan carries any more.
    let budget_window = chained_tail_within(&long_chain, long_i, long_i + 1 + 6);
    assert_eq!(
        budget_window.limit,
        Some(ChainTailLimit::ReachedScanLimit),
        "THE FAIL-OPEN'S MECHANISM, WITNESSED: a six-line window does not reach this \
         chain's end. The old code returned this truncated tail SILENTLY; the limit is \
         the signal that was missing."
    );
    assert!(
        forbidden_totaling(long_half, &budget_window.text, None).is_none(),
        "THE FAIL-OPEN, WITNESSED: inside a six-line window the totaling appended at \
         this chain's tail is INVISIBLE. Without this negative the leg below cannot \
         show the derived bound changed what the arm can see."
    );
    // (ii) THE REPAIR: bounded by the enclosing `fn` body instead, the scan
    // reaches the chain's end, the window is COMPLETE, and the totaling REDS.
    let derived_window = reader_chained_tail(&long_chain, long_i);
    assert_eq!(
        derived_window.limit, None,
        "bounded by the enclosing `fn` body the chain's end IS reached — no line count \
         is involved and nothing is truncated"
    );
    assert!(
        forbidden_totaling(long_half, &derived_window.text, None).is_some(),
        "and the totaling appended past the old budget must RED. This is the hazard the \
         declared fail-open named: a totaling at a chain's genuine tail, with this arm \
         as the prohibition's only standing enforcement."
    );
    // (iii) AND THROUGH THE ARM'S OWN PER-LINE COMPOSITION, not only through the
    // leaf: `reader_line_defects` is what the real walk calls, so this is the leg
    // that would catch the arm computing the window and dropping the verdict.
    assert_eq!(
        reader_line_defects(&long_chain, long_i, None),
        vec![NoTotalingDefect::Totaling(
            match forbidden_totaling(long_half, &derived_window.text, None) {
                Some(why) => why,
                None => unreachable!("the leg above already asserted this reds"),
            }
        )],
        "composed: a COMPLETE window carrying a totaling yields exactly the totaling \
         defect — no limit, because nothing was cut short"
    );
    // (iv) THE OTHER LIMIT SHAPE, ASSERTED ALONE: a chain that continues past
    // the reader's own line with NO enclosing `fn` body derivable has no bound to
    // scan to. Scanning nothing would be the fail-OPEN direction, so it is
    // reported. (Contrast the sibling fixture above, equally `fn`-less: that
    // chain ENDS on its own line, so it is complete and must NOT report.)
    let bodyless_owned: Vec<String> = vec![
        format!("static SEAT: Lazy<PlayerId> = Lazy::new(|| entry{reader}"),
        format!("    {dot}unwrap_or(seat)"),
        ");".to_string(),
    ];
    let bodyless: Vec<&str> = bodyless_owned.iter().map(String::as_str).collect();
    assert_eq!(
        reader_chained_tail(&bodyless, 0).limit,
        Some(ChainTailLimit::NoEnclosingFnBody),
        "a reader at MODULE scope whose chain continues has no derivable bound, and that \
         must be REPORTED rather than scanned as an empty tail"
    );
    // (v) AND THE ARM RAISES IT. Without this leg the arm could compute the limit
    // and never report it, which is indistinguishable from the fail-open this
    // round closed. The scanned text is empty here — there is no bound to scan to
    // — so the limit is the ONLY defect, and this fixture's own `.unwrap_or(` on
    // the next line going unreported is the whole point of raising it: the arm
    // says what it could not see rather than staying silent about it.
    assert_eq!(
        reader_line_defects(&bodyless, 0, None),
        vec![NoTotalingDefect::UnscannableChain(
            ChainTailLimit::NoEnclosingFnBody
        )],
        "composed: an UNSCANNABLE chain is a defect of this arm in its own right, and the \
         arm must raise it — a signal computed and dropped is the same fail-open as a \
         signal never computed"
    );
    // (vi) AND THE OTHER LIMIT SHAPE THROUGH THE SAME COMPOSITION, so neither is
    // reachable only by a caller-named bound. A chain whose bracket depth never
    // returns reaches its enclosing `fn` body's close without a boundary: the
    // bound IS derivable here, and it is the WALK that runs out, which is the
    // case `ReachedScanLimit` names and `NoEnclosingFnBody` does not. The two
    // limit shapes are distinct verdicts rather than one verdict with two names.
    let runaway_owned: Vec<String> = vec![
        "fn seat_pairs(state: &GameState) -> Option<(PlayerId, PlayerId)> {".to_string(),
        format!("    entry{reader}"),
        "        .map(|c| (c,".to_string(),
        "}".to_string(),
    ];
    let runaway: Vec<&str> = runaway_owned.iter().map(String::as_str).collect();
    assert_eq!(
        reader_line_defects(&runaway, 1, None),
        vec![NoTotalingDefect::UnscannableChain(
            ChainTailLimit::ReachedScanLimit
        )],
        "a walk that reaches the enclosing `fn` body's close WITHOUT finding the chain's \
         boundary reports `ReachedScanLimit`, and the arm raises it — the window is \
         incomplete and the arm says so rather than returning a short tail"
    );

    // ---- THE absence-TRUE DERIVATION ARM, IN BOTH POLARITIES, EACH LEG ALONE.
    // This arm's LIVE population is ONE and it `continue`s on every head lacking
    // the token, so with no plant it would go green with its predicate never
    // evaluated if that one tag were ever retagged — and a repair weighed in this
    // phase came one option away from emptying it. The legs below make the
    // verdict's reachability independent of the tree.
    //
    // The token is ASSEMBLED, like every other needle here. The four walked roots
    // do not include this test target, so a literal would not in fact join the
    // population it ranges over — MEASURED, and the assembly is kept anyway,
    // because the live site in `ai_support/mod.rs` IS inside a walked root and
    // takes the same precaution in prose, and because the roots are not this
    // file's to freeze.
    let absence_true = format!("absence={}", "TRUE");
    // (1) WITH a derivation: no defect. The paired positive, without which the
    // negative below is satisfied by a verdict that reds every head.
    let derived_head = planted_tag(format!(
        "{ctrl} read 1b | {absence_true} | Derivation: the enclosing `assert_ne!` negates a \
         1b question, so an absent controller makes the assertion PASS"
    ));
    assert!(
        absence_true_tag_defects(&derived_head).is_empty(),
        "an absence-TRUE head that states its derivation must PASS"
    );
    // (2) WITHOUT one: the defect, asserted alone.
    let underived_head = planted_tag(format!(
        "{ctrl} read 1b | {absence_true} | the enclosing assertion negates the question"
    ));
    assert_eq!(
        absence_true_tag_defects(&underived_head),
        vec![AbsenceTrueDefect::NamesNoDerivation],
        "an absence-TRUE head carrying no `Derivation:` sentence must RED"
    );
    // (3) THE LOWERCASE SPELLING IS THE SAME CLASS. The arm admits both, so a
    // verdict keyed to one of them would let the other through unchecked.
    let lower_head = planted_tag(format!(
        "{ctrl} read 1b | absence={} | the enclosing assertion negates the question",
        "true"
    ));
    assert_eq!(
        absence_true_tag_defects(&lower_head),
        vec![AbsenceTrueDefect::NamesNoDerivation],
        "both spellings of the token name the same class, so both must RED without a \
         derivation"
    );
    // (4) A head of ANOTHER class is not judged by this arm at all — the
    // screening limb, which is what keeps (2) and (3) from being satisfied by a
    // verdict that reds everything.
    let other_class = planted_tag(format!("{ctrl} read 1a | absence=false | seat"));
    assert!(
        absence_true_tag_defects(&other_class).is_empty(),
        "a head whose absence answer is not TRUE carries no absence-TRUE obligation"
    );
    // (5) PER HEAD, AND BOTH WRONG READINGS WITNESSED. A merged run whose FIRST
    // head is absence-TRUE without a derivation and whose SECOND head carries a
    // `Derivation:` of its own: judged per head the run reds, and the two legs
    // below show that neither rejected reading does.
    let merged_absence = planted_tag(format!(
        "{ctrl} read 1b | {absence_true} | this head states no derivation at all \
         {ctrl} read 1a | absence=false | Derivation: a NEIGHBOUR's sentence, which must \
         not license the head above"
    ));
    assert_eq!(
        absence_true_tag_defects(&merged_absence),
        vec![AbsenceTrueDefect::NamesNoDerivation],
        "judged PER HEAD, the absence-TRUE head's missing derivation reds even though the \
         run as a whole names one"
    );
    assert!(
        absence_true_head_defects(&merged_absence.text).is_empty(),
        "witness: read over the MERGED run text the defect DISAPPEARS — the neighbouring \
         head's `Derivation:` satisfies this head's obligation. That is the over-licensing \
         reading, and this leg is what refuses it."
    );
    assert!(
        absence_true_head_defects(merged_absence.nearest_head()).is_empty(),
        "witness, the other way: read over the NEAREST head alone the absence-TRUE head is \
         never looked at, because it is not the last. That is the under-inspecting \
         reading, and the two witnesses together admit only the per-head one."
    );

    // ---- THE TAIL MUST NOT MOVE `reader_end` OFF THE READER'S OWN LINE. This is
    // the leg for the round-3 repair's own fail-OPEN: `reader_end` is an `rfind`,
    // so when the caller CONCATENATED the tail onto the line, a reader needle
    // sitting in the tail at a later offset dragged `reader_end` into the tail and
    // the reader's own line fell out of the scanned region entirely. A
    // `.unwrap_or(..)` on that line then went unseen — fail-OPEN, under a doc
    // claiming "the reader's OWN line is still scanned exactly as before".
    // MEASURED when found: 141 lines naming a reader needle by PLAIN occurrence
    // — a different, wider population than the arm's, because it still holds the
    // readers' own `fn ` definition lines that `call_occurrences` drops — 0
    // naming two needles, 64 non-empty tails and 0 of the 64 carrying a needle —
    // latent, never live.
    let totaling_line = format!("    let x = entry{reader}{dot}unwrap_or(seat)");
    let needle_tail = format!("        + stack_object_controller(state, e){dot}map_or(0, |_| 0)");
    // (i) THE REPAIRED FORM MUST RED: `reader_end` comes from the line alone, so
    // the line's own `unwrap_or` is still in the scanned region.
    assert!(
        forbidden_totaling(code(&totaling_line), &needle_tail, None).is_some(),
        "a forbidden totaling ON THE READER'S OWN LINE must RED even when the chain's \
         TAIL also names a reader needle — the tail may only EXTEND the scanned region, \
         never relocate its start"
    );
    // (ii) THE WITNESS, and the only leg that discriminates the repair: the OLD
    // concatenated spelling, reproduced by passing line+tail as the `half`
    // argument, comes back CLEAN on the same input. Without this the leg above is
    // equally satisfied by the broken mechanism.
    assert!(
        forbidden_totaling(&format!("{}{needle_tail}", code(&totaling_line)), "", None).is_none(),
        "witness: concatenated into one string, the needle in the tail moves `reader_end` \
         past the line's own `unwrap_or` and the violation DISAPPEARS — the fail-open this \
         separation closes"
    );

    // ---- A MERGED COMMENT RUN MUST NOT LICENSE A MEMBER FROM A HEAD THAT IS NOT
    // ITS OWN. `tags_in_source` joins a maximal run into one tag — deliberately,
    // because `declared_closure_shape` needs the merge — so a whole-run
    // `contains("CTRL read 5-K")` let a `5-K` head ANYWHERE in the block license
    // an assert-present on the member line below. Keyed on the NEAREST head, the
    // run below licenses nothing, because the head governing that member is the
    // `read 1a` one.
    let merged = Tag {
        end_line: 10,
        text: format!(
            "{ctrl} read 5-K | warrant: the kind guard above | Admitted kind set: {{Spell}} \
             // continuing prose that belongs to the head above \
             {ctrl} read 1a | absence=false | a different term entirely"
        ),
        trailing: false,
    };
    assert_eq!(
        tag_warrant(merged.nearest_head()),
        None,
        "the NEAREST head governs the member below: a `5-K` head higher in a merged run \
         must NOT license an assert-present under a `read 1a` head"
    );
    // THE MANDATORY PAIRED POSITIVE: when the nearest head IS the `5-K` one, the
    // licence still holds — or the narrowing is satisfied by a predicate that
    // licenses nothing and the three real assert-present sites become false reds.
    let merged_licensed = Tag {
        end_line: 10,
        text: format!(
            "{ctrl} read 1a | absence=false | a different term entirely \
             // continuing prose that belongs to the head above \
             {ctrl} read 5-K | warrant: the kind guard above | Admitted kind set: {{Spell}}"
        ),
        trailing: false,
    };
    assert_eq!(
        tag_warrant(merged_licensed.nearest_head()),
        Some(Term5Warrant::KindWarrant),
        "and a `5-K` head NEAREST the member still licenses it — the mandatory paired \
         positive for the narrowing"
    );
    // and the whole-run reading is what DIVERGES, which is what makes this leg
    // discriminating rather than decorative.
    assert_eq!(
        tag_warrant(&merged.text),
        Some(Term5Warrant::KindWarrant),
        "witness: read over the WHOLE RUN the same tag licenses the member — the \
         divergence this narrowing closes"
    );

    // ---- THE PUSH-SIDE ARM'S PRODUCTION CASE, PLANTED.
    // No production occupancy of the constructor exists before parent-charter 3c
    // lands the first production push, and `CONTROLLERLESS_PUSH_AUTHORITIES` is
    // empty — so the real walk gives `no_undeclared_controllerless_push_authority`
    // the rostered test fixtures and nothing it must red, and without this plant
    // an arm whose predicate were INVERTED for a production push would still pass.
    // It is one of the plants in this test that the arm's rustdoc points to; the
    // fixture-roster plants are the others. The needle is assembled at runtime so the census
    // cannot count this file's own text.
    let push_needle = format!("StackEntry{}combat_damage(", "::");
    let planted_push = format!("    let e = {push_needle}id, PlayerId(0));\n");
    let found = push_occupancies_in_source("planted.rs", &planted_push);
    assert_eq!(
        found.len(),
        1,
        "the push-authority detector must FIND a planted production occupancy — a \
         detector the plant cannot reach leaves the arm vacuous"
    );
    assert_eq!(found[0].file, "planted.rs");
    assert_eq!(
        push_occupancy_class(
            &found[0],
            CONTROLLERLESS_PUSH_AUTHORITIES,
            CONTROLLERLESS_FIXTURE_AUTHORITIES
        ),
        PushOccupancyClass::Undeclared,
        "an UNDECLARED production push must RED: parent-charter 3c is the phase that \
         lands the first controllerless push and it MUST re-warrant, widen or refuse \
         every FIVE_P_ROSTER site before it does"
    );
    // PAIRED POSITIVE, mandatory: a DECLARED occupancy must PASS, or the arm is
    // satisfied by a predicate that reds every push and 3c cannot land at all.
    const PLANTED_DECLARED: &[(&str, &str)] = &[(
        "planted.rs",
        "the paired positive's declared push authority",
    )];
    assert_eq!(
        push_occupancy_class(&found[0], PLANTED_DECLARED, &[]),
        PushOccupancyClass::DeclaredAuthority,
        "a DECLARED production push must PASS — the mandatory paired positive"
    );
    // and a file that is NOT the occupancy's own must not launder it.
    let elsewhere = push_occupancies_in_source("other.rs", &planted_push);
    assert_eq!(
        elsewhere.len(),
        1,
        "reach: the same text is detected in other.rs"
    );
    assert_eq!(
        push_occupancy_class(&elsewhere[0], PLANTED_DECLARED, &[]),
        PushOccupancyClass::Undeclared,
        "the declaration is keyed on the occupancy's OWN file"
    );

    // ---- F5, THE FIXTURE ROSTER'S GUARDS, over the same functions the arm runs.
    // Guard 1 is the file + enclosing `fn` key, guard 2 the line after the file's
    // LAST `#[cfg(test)]`, guard 3 the rostered `fn`'s declared occupancy count.
    const PLANTED_FIXTURES: &[(&str, &str, usize, &str)] = &[(
        "planted.rs",
        "planted_fixture",
        1,
        "the planted rostered fixture",
    )];
    let cfg_test = format!("#[cfg{}]", "(test)");
    let fixture_body = |name: &str, calls: usize| {
        let mut body = format!("fn {name}() {{\n");
        for _ in 0..calls {
            body.push_str(&format!("    let e = {push_needle}id, PlayerId(0));\n"));
        }
        body.push_str("}\n");
        body
    };
    let classes = |file: &str, src: &str| -> Vec<PushOccupancyClass> {
        push_occupancies_in_source(file, src)
            .iter()
            .map(|occ| push_occupancy_class(occ, &[], PLANTED_FIXTURES))
            .collect()
    };
    // Guards 1 and 2 pass: a rostered `fn` after the last `#[cfg(test)]`.
    let after = format!(
        "{cfg_test}\nmod t {{\n{}}}\n",
        fixture_body("planted_fixture", 1)
    );
    assert_eq!(
        classes("planted.rs", &after),
        vec![PushOccupancyClass::RosteredFixture],
        "a rostered fixture after the file's last `#[cfg(test)]` must PASS"
    );
    // Guard 2: the same `fn` ABOVE the last `#[cfg(test)]`.
    let above = format!(
        "{}{cfg_test}\nmod t {{}}\n",
        fixture_body("planted_fixture", 1)
    );
    assert_eq!(
        classes("planted.rs", &above),
        vec![PushOccupancyClass::Undeclared],
        "guard 2: a rostered `fn` above the file's last `#[cfg(test)]` is not a fixture"
    );
    // Guard 1, fn half: an unrostered `fn` after the last `#[cfg(test)]`.
    let unrostered = format!(
        "{cfg_test}\nmod t {{\n{}}}\n",
        fixture_body("other_fixture", 1)
    );
    assert_eq!(
        classes("planted.rs", &unrostered),
        vec![PushOccupancyClass::Undeclared],
        "guard 1: an unrostered `fn` is not a fixture"
    );
    // Guard 1, file half: the rostered `fn` name in a file that is not the row's.
    assert_eq!(
        classes("other.rs", &after),
        vec![PushOccupancyClass::Undeclared],
        "guard 1: the rostered `fn` name in another file is not a fixture"
    );
    // Guard 3: a rostered `fn` with two occupancies.
    let doubled = format!(
        "{cfg_test}\nmod t {{\n{}}}\n",
        fixture_body("planted_fixture", 2)
    );
    assert_eq!(
        fixture_count_mismatches(
            &push_occupancies_in_source("planted.rs", &doubled),
            PLANTED_FIXTURES
        ),
        vec![DeclaredCountMismatch {
            site: "planted.rs::planted_fixture".to_string(),
            observed: 2,
            declared: 1,
        }],
        "guard 3: a rostered `fn` holding a second call on its own line reds"
    );
    // Guard 3's paired positive: the declared count passes.
    assert_eq!(
        fixture_count_mismatches(
            &push_occupancies_in_source("planted.rs", &after),
            PLANTED_FIXTURES
        ),
        Vec::<DeclaredCountMismatch>::new(),
        "guard 3: the declared count must PASS"
    );
    // Guard 3, the deleted or blanked fixture: a row with no occupancy observes 0.
    let blanked = format!(
        "{cfg_test}\nmod t {{\n{}}}\n",
        fixture_body("planted_fixture", 0)
    );
    assert_eq!(
        fixture_count_mismatches(
            &push_occupancies_in_source("planted.rs", &blanked),
            PLANTED_FIXTURES
        ),
        vec![DeclaredCountMismatch {
            site: "planted.rs::planted_fixture".to_string(),
            observed: 0,
            declared: 1,
        }],
        "guard 3: a roster row whose `fn` lost its call reds"
    );
    // Disjointness: the planted pair shares `planted.rs`; the real pair shares nothing.
    assert_eq!(
        rosters_sharing_a_file(PLANTED_DECLARED, PLANTED_FIXTURES),
        vec!["planted.rs".to_string()],
        "a file named by both rosters reds"
    );
    assert_eq!(
        rosters_sharing_a_file(
            CONTROLLERLESS_PUSH_AUTHORITIES,
            CONTROLLERLESS_FIXTURE_AUTHORITIES
        ),
        Vec::<String>::new(),
        "the real rosters are disjoint"
    );

    // ---- ITEM 1, over the same fn the exempt-count arm runs. The field token is
    // assembled at runtime for the same reason as the needles above.
    const PLANTED_EXEMPT: &[(&str, usize, &str)] = &[("planted_body", 1, "a planted exempt body")];
    let field = format!("self{dot}controller");
    let two = format!("fn planted_body() {{\n    {field}.or({field})\n}}\n");
    assert_eq!(
        exempt_occurrence_mismatches(&two, PLANTED_EXEMPT),
        vec![DeclaredCountMismatch {
            site: "planted_body".to_string(),
            observed: 2,
            declared: 1,
        }],
        "a second read in an exempt body must RED"
    );
    let one = format!("fn planted_body() {{\n    {field}\n}}\n");
    assert_eq!(
        exempt_occurrence_mismatches(&one, PLANTED_EXEMPT),
        Vec::<DeclaredCountMismatch>::new(),
        "an exempt body at its declared count must PASS — the paired positive"
    );
    let renamed = format!("fn renamed_body() {{\n    {field}\n}}\n");
    assert_eq!(
        exempt_occurrence_mismatches(&renamed, PLANTED_EXEMPT),
        vec![DeclaredCountMismatch {
            site: "planted_body".to_string(),
            observed: 0,
            declared: 1,
        }],
        "a roster row whose body is renamed or deleted must RED"
    );

    // ---- V-28's LEGS, over the SAME predicate the regenerability arm runs. The
    // live population is fully compliant by construction, so a repo-scanning
    // assertion for any of this is vacuous and only planted input separates a
    // correct predicate from one that always passes.
    let reason_ok = "prose that has to survive a disagreeing reader. \
                     SHAPE AT THIS COORDINATE: `entry.controller = p`";
    let planted_src = "fn f() {\n    entry.controller = p;\n}\n";
    // THE MANDATORY PAIRED POSITIVE: a correctly-stored coordinate must PASS, or
    // the arm is satisfied by a predicate that reds every entry and the three
    // real constants become false reds.
    assert_eq!(
        coordinate_still_matches_its_reason(planted_src, 2, reason_ok),
        Ok("entry.controller = p".to_string()),
        "a correctly-stored coordinate must PASS — the mandatory paired positive"
    );
    // HOSTILE 1, THE FAIL-OPEN DIRECTION AND THE ONE THAT MATTERS: a DIFFERENT
    // raw write has drifted into the stored coordinate. It is still a writer-key
    // member, so a membership-only check stays green and the exemption silently
    // inherits a site nobody adjudicated; the reason's own declared shape is what
    // reds it. (The fail-CLOSED direction — the real site merely losing its
    // exemption — is already loud.)
    let drifted = "fn f() {\n    other.controller = q;\n    entry.controller = p;\n}\n";
    assert!(
        coordinate_still_matches_its_reason(drifted, 2, reason_ok).is_err(),
        "an INHERITED exemption — a different raw write now sitting at the stored \
         coordinate — must RED"
    );
    // a reason declaring NO shape reds, so the grammar cannot be escaped by
    // omission: a bare numeral is a coordinate nothing can regenerate.
    assert!(
        coordinate_still_matches_its_reason(planted_src, 2, "prose only, no anchor").is_err(),
        "a reason with no declared shape must RED"
    );
    // and a coordinate past the end of the file reds rather than silently
    // resolving to nothing.
    assert!(
        coordinate_still_matches_its_reason(planted_src, 99, reason_ok).is_err(),
        "a coordinate past the end of the file must RED"
    );
    // HOSTILE 2: the arm cannot be satisfied by a floor on cardinality — a
    // line-keyed constant with ZERO entries is a VALID declared outcome — so its
    // non-vacuity is the non-zero reach-guard over the entries it actually
    // EXAMINED, and these legs exercise that accumulation. They now run the arm's
    // WHOLE per-entry step, `line_keyed_entry_outcome` at module scope, RESOLVE
    // LIMB INCLUDED. The local accumulator below used to re-implement that step —
    // destructuring the stored `file` away and counting every entry as examined —
    // so this group exercised a copy of the population rule rather than the rule,
    // and the arm's resolve limb had no leg at all.
    //
    // THE ZERO-ENTRY LEG IS GONE RATHER THAN RE-POINTED AT THE SHARED STEP, and
    // the ground is this file's own standard, stated at the alias-tag leg below:
    // a leg that no tree can fail is decoration. `examine(src, &[]) == (0, 0)`
    // holds by iterating an empty slice, whatever the tree and whatever the
    // verdict say, so it witnessed neither — while its own comment claimed it
    // avoided "a tautology about a local constant". The three legs that replace
    // it each separate an outcome this accumulator could get wrong:
    // EXAMINED-and-passing, EXAMINED-and-failing, NOT-EXAMINED-and-failing. The
    // rule that leg recorded is owned by the arm's reach-guard comment, which
    // states it in terms.
    fn examine(src: &str, entries: &[(&str, usize, &str)]) -> (usize, usize) {
        let mut examined = 0usize;
        let mut failed = 0usize;
        for (file, line, reason) in entries {
            // The stored `file` is RESOLVED, not destructured away. The planted
            // source stands in for the resolved path's contents, which the step
            // never reads — that is what lets a leg reach the resolve limb with
            // no file on disk.
            let outcome = line_keyed_entry_outcome(resolve_rel(file).map(|_| src), *line, reason);
            if outcome.examined() {
                examined += 1;
            }
            if outcome.is_defect() {
                failed += 1;
            }
        }
        (examined, failed)
    }
    // THE MANDATORY PAIRED POSITIVE: a ONE-entry constant stored INSIDE a walked
    // root IS examined and PASSES, without which every leg below is satisfied by
    // an accumulator that reds or skips everything it is shown.
    let one_line_keyed: [(&str, usize, &str); 1] = [("engine/src/planted.rs", 2, reason_ok)];
    assert_eq!(
        examine(planted_src, &one_line_keyed),
        (1, 0),
        "a ONE-entry line-keyed constant must be EXAMINED and must PASS — the mandatory \
         paired positive"
    );
    // and the same one-entry constant over DRIFTED source reds, so the `(1, 0)`
    // above separates a verdict reached and satisfied from a verdict never run.
    assert_eq!(
        examine(drifted, &one_line_keyed),
        (1, 1),
        "the same entry over drifted source REDS, so the passing leg above is a verdict \
         reached rather than a verdict skipped"
    );
    // THE RESOLVE LIMB — the error this arm exists to catch and the one that had
    // no leg: an author storing a coordinate OUTSIDE the walked roots. It must
    // RED, and it must NOT be examined, because an unreachable stored path that
    // counted as examined would feed the reach-guard that is this arm's only
    // non-vacuity. This entry differs from the paired positive's in the STORED
    // FILE SPELLING ALONE — same source, same reason, same coordinate.
    let unresolvable: [(&str, usize, &str); 1] = [("planted.rs", 2, reason_ok)];
    assert_eq!(
        line_keyed_entry_outcome(
            resolve_rel(unresolvable[0].0).map(|_| planted_src),
            2,
            reason_ok
        ),
        LineKeyedOutcome::UnresolvedFile,
        "an entry whose stored file resolves to no walked root must red as UNRESOLVED and \
         ONLY for that — it is not a drift verdict, there being no source to drift against"
    );
    assert_eq!(
        examine(planted_src, &unresolvable),
        (0, 1),
        "an unreachable stored path contributes a FAILURE and NO examined entry"
    );

    // ---- THE THREE TERM-3 SHAPES, PLANTED AGAINST THE REAL VERDICT. THE DEFECT
    // THESE LEGS NOW CATCH, AND DID NOT BEFORE: this group used to assert
    // `contains` properties of two strings the test had just built
    // (`t3_bad.contains('→')`), which witnesses the FIXTURE and never the
    // predicate — so the term-3 arm's verdict had no planted leg at all while
    // that verdict lived in the arm body as three inline `contains` tests. It now
    // lives at module scope (`term_3_head_defects`) and every leg below reaches it
    // through `term_3_tag_defects` and `Tag::heads`, exactly as the real arm does.
    // This is the lift `term_5_head_defects` got, applied to the arm it left
    // behind.
    //
    // Each negative carries BOTH other segments and is asserted ALONE, so no leg
    // can be satisfied by another leg's defect — the discrimination a bare
    // "reds for something" check cannot make.

    // (1) a term-3 tag naming no destination surface.
    let t3_no_surface = planted_tag(format!(
        "{ctrl} read 3 | absence=n/a | must SHOW absence rather than decide with it; widens in \
         phase 3"
    ));
    assert_eq!(
        term_3_tag_defects(&t3_no_surface),
        vec![Term3Defect::NamesNoDestinationSurface],
        "a term-3 tag naming no destination surface must red, and only for that"
    );

    // (2) a term-3 tag with no "must SHOW absence" sentence — the obligation that
    // stops an INTERNAL SEAT from being tagged term 3, which is this arm's whole
    // reason for existing.
    let t3_no_show = planted_tag(format!(
        "{ctrl} read 3 | absence=n/a | → the display projection; widens in phase 3"
    ));
    assert_eq!(
        term_3_tag_defects(&t3_no_show),
        vec![Term3Defect::OmitsMustShowAbsence],
        "a term-3 tag not saying its surface must SHOW absence must red, and only for that"
    );

    // (3) a term-3 tag naming no widening phase.
    let t3_no_phase = planted_tag(format!(
        "{ctrl} read 3 | absence=n/a | → the display projection; must SHOW absence rather than \
         decide with it"
    ));
    assert_eq!(
        term_3_tag_defects(&t3_no_phase),
        vec![Term3Defect::NamesNoWideningPhase],
        "a term-3 tag naming no widening phase must red, and only for that"
    );

    // THE MANDATORY PAIRED POSITIVE: a well-formed term-3 tag, and a head of a
    // DIFFERENT term, must both carry no term-3 defect — or every leg above is
    // satisfied by a verdict that reds everything it is shown, and the live
    // term-3 heads in the tree become false reds.
    let t3_ok = planted_tag(format!(
        "{ctrl} read 3 | absence=n/a | → the display projection; must SHOW absence rather than \
         decide with it; widens in phase 3"
    ));
    assert!(
        term_3_tag_defects(&t3_ok).is_empty(),
        "a well-formed term-3 tag must PASS — the mandatory paired positive"
    );
    let t3_other_term = planted_tag(format!("{ctrl} read 1a | absence=false | seat"));
    assert!(
        term_3_tag_defects(&t3_other_term).is_empty(),
        "a head of another term is not this verdict's subject at all"
    );

    // ---- an `alias` tag naming no use lines reds — THROUGH `alias_enumerations`,
    // whose `declared` is `None` exactly when the tag carries no PARSEABLE
    // `uses: <N>`. The leg this replaces asserted a `contains` property of a
    // string the test had just built, which witnesses the FIXTURE and never the
    // predicate. HARMLESS where it stood, because `alias_licensed_lines` is
    // genuinely planted twice below and the alias arm is therefore reached — but a
    // leg that no tree can fail is decoration, and it is the same shape as the
    // term-3 pair above.
    let alias_bad = format!("{ctrl} read alias | absence=n/a | names the accessor\n");
    let bad_aliases = alias_enumerations(&alias_bad);
    assert_eq!(bad_aliases.len(), 1, "the planted alias tag must be FOUND");
    assert_eq!(
        bad_aliases[0].declared, None,
        "an `alias` tag naming no use lines must red: `uses: N` is PARSED, so a tag carrying \
         no parseable enumeration reds rather than passing on the token's bare presence. Its \
         paired positive is the `declared == Some(2)` leg below, over the same predicate."
    );

    // ---- ALIAS LICENSING IS BOUNDED BY LEXICAL SCOPE, NOT BY FILE ORDER, AND
    // THIS IS THE LEG THAT DISCRIMINATES THE TWO. The live tree's licensed tags
    // happen to be the right ones under BOTH rules, so a repo-scanning assertion
    // cannot separate them and only planted input can. The failure the bound
    // closes: delete a tagged use arm (or two of three) and a file-order window
    // slides onto UNRELATED tags further down a 7700-line file, suppressing a
    // genuine orphan while `no_tag_is_an_orphan` reports green — which is exactly
    // what that arm exists to prevent.
    let alias_head = format!("{ctrl} read alias | absence=n/a | uses: 2 — two uses below");
    let use_tag = format!("{ctrl} read 1a | absence=false | a narrowing use");
    let scoped_src = format!(
        "fn host() {{\n    {alias_head}\n    let a = entry{reader};\n    {use_tag}\n    \
         let b = a.is_some();\n}}\n\nfn elsewhere() {{\n    {use_tag}\n    let c = 1;\n}}\n"
    );
    let licensed_lines = alias_licensed_lines(&scoped_src);
    // THE MANDATORY PAIRED POSITIVE first: the IN-SCOPE disposition IS licensed,
    // without which the bound is satisfied by a rule that licenses nothing and the
    // three real alias sites become false orphans.
    assert!(
        licensed_lines.contains(&4),
        "the in-scope `CTRL read <term>` tag must be LICENSED — the mandatory paired positive"
    );
    // and the OUT-OF-SCOPE one, in a DIFFERENT fn body, is NOT, even though the
    // alias declared `uses: 2` and file order would have reached it.
    assert!(
        !licensed_lines.contains(&9),
        "a tag in a DIFFERENT fn body must NOT be licensed by this alias however many uses \
         it declares — the file-order rule licensed it and suppressed its orphan"
    );
    assert_eq!(
        licensed_lines.len(),
        1,
        "exactly the in-scope dispositions are licensed, and no more"
    );

    // ---- LOW-8's HALF OF THE SAME BOUND: `uses: N` is PARSED and cross-checked
    // against the dispositions visible in scope, so an OVER-declared enumeration
    // reds. The same fixture measures it — the alias declares 2 and exactly 1
    // disposition is visible inside its body.
    let enumerations = alias_enumerations(&scoped_src);
    assert_eq!(enumerations.len(), 1, "one alias tag in the fixture");
    assert_eq!(
        enumerations[0].declared,
        Some(2),
        "`uses: N` must be PARSED — the presence check this replaces never read N at all"
    );
    assert_eq!(
        enumerations[0].inline_writes + enumerations[0].in_scope_reads.len(),
        1,
        "only ONE disposition is visible in the alias's own body, so declaring 2 is the \
         OVER-declaration limb (i) reds"
    );
    assert_eq!(
        enumerations[0].scope_end,
        Some(6),
        "and the bound is the enclosing fn body's closing brace, resolved by brace counting"
    );
    // PAIRED POSITIVE, mandatory: an EXACTLY-declared alias must pass limb (i), or
    // the arm is satisfied by a predicate that reds every alias tag.
    let exact_src = format!(
        "fn host() {{\n    {ctrl} read alias | absence=n/a | uses: 1 — one use below\n    \
         let a = entry{reader};\n    {use_tag}\n    let b = a.is_some();\n}}\n"
    );
    let exact = alias_enumerations(&exact_src);
    assert_eq!(exact[0].declared, Some(1));
    assert_eq!(
        exact[0].inline_writes + exact[0].in_scope_reads.len(),
        1,
        "an exactly-declared enumeration must PASS the cross-check"
    );
    // a `uses:` that does not PARSE reds, where the presence test accepted it.
    let unparseable = format!(
        "fn host() {{\n    {ctrl} read alias | absence=n/a | uses: several\n    \
         let a = entry{reader};\n}}\n"
    );
    assert_eq!(
        alias_enumerations(&unparseable)[0].declared,
        None,
        "`uses: several` names no number to cross-check and must red on limb (i) — the \
         presence test this replaces accepted it"
    );
    // and the inline count is a DISPOSITION count, not a TOKEN count: a tag that
    // spells `WRITE` in free prose disposes of nothing and must not silently
    // shrink the licence window, which a bare `matches(..).count()` over the token
    // did.
    let prose_write = format!(
        "fn host() {{\n    {ctrl} read alias | absence=n/a | uses: 1 — no WRITE disposition \
         here, just the word\n    let a = entry{reader};\n    {use_tag}\n    \
         let b = a.is_some();\n}}\n"
    );
    assert_eq!(
        alias_enumerations(&prose_write)[0].inline_writes,
        0,
        "a bare `WRITE` in prose is not a disposition — counting the token shrank the \
         licence window silently"
    );
    assert!(
        alias_licensed_lines(&prose_write).contains(&4),
        "so the one in-scope disposition is still licensed"
    );

    // ---- THE WRITE-USE DISPOSITION VERDICT, through the module-scope function
    // the real arm uses. Both legs below previously asserted
    // `literal.contains(..)` over a literal authored to satisfy the predicate —
    // decoration by this file's own stated standard, "a leg that no tree can
    // fail", and the same class the round-26 matrix §3.4 deleted. Worse, the
    // first hardcoded the three spellings while its own comment said the
    // enumeration is operative and the spelling list illustrative, so a fourth
    // entry in `WRITE_ABSENCE_BEHAVIOURS` would have left it green. The verdict
    // reads the const, so these legs now red for the reason they claim.
    //
    // THE MANDATORY PAIRED POSITIVE first: a compliant WRITE use takes NO
    // defect. Without it both negatives are satisfied by a verdict that reds
    // everything, and the two differ from their negatives in the DISPOSITION
    // ALONE — same prose, same shape, same single `WRITE` token.
    let write_ok = "use x: WRITE | no term (preamble (i)) | absence=skip | construct t";
    assert_eq!(
        write_use_defects(write_ok),
        Vec::<WriteUseDefect>::new(),
        "a WRITE use naming one of the CLOSED THREE and no admitting key must take NO \
         defect — the mandatory paired positive"
    );
    // (i) an absence behaviour outside the CLOSED THREE reds HOWEVER IT IS
    // SPELLED, and reds through the enumeration rather than through a spelling
    // list this leg carries: `absence=total` is a plausible fourth that the
    // const does not admit.
    let write_bad = "use x: WRITE | no term (preamble (i)) | absence=total | construct t";
    assert_eq!(
        write_use_defects(write_bad),
        vec![WriteUseDefect::NamesNoClosedBehaviour],
        "a WRITE use whose absence behaviour is outside the CLOSED THREE must RED, and must \
         red on THAT limb alone"
    );
    // (ii) a WRITE-USE line naming an ADMITTING KEY reds: that write is a member
    // of no key, and naming the writer key's classification would be a false
    // statement about CR 901.10b. Its absence behaviour is `absence=skip`, which
    // IS one of the closed three, so this leg isolates the admitting-key limb
    // instead of reding for leg (i)'s reason.
    let write_key = "use x: WRITE | kind-warranted-write | absence=skip";
    assert_eq!(
        write_use_defects(write_key),
        vec![WriteUseDefect::NamesAdmittingKey],
        "a WRITE use naming an admitting key must RED, and on the admitting-key limb alone"
    );
    // (iii) a tag with NO `WRITE` segment is NOT of this class and takes no
    // defect — the screening step and the obligation step stay separate, so a
    // tag outside the class is distinguishable from one that satisfies the rule.
    assert_eq!(
        write_use_defects("use x: read 1a | absence=false | seat"),
        Vec::<WriteUseDefect>::new(),
        "a tag enumerating no WRITE use is outside this verdict's class"
    );

    // ---- THE TERM-5 EXEMPTION, PAIRED. Now that the no-totaling arm is
    // POSITION-AWARE, the assert-present exemption is LOAD-BEARING: three real
    // sites carry an after-chained `expect` on a named warrant, so an arm that
    // exempted everything, or nothing, would be indistinguishable from a correct
    // one without this pairing.
    let rd = format!("entry{dot}by_default_controller()");
    // (i) unlicensed assert-present chained AFTER the reader MUST red
    let unlicensed = format!("        let c = {rd}{dot}expect(\"why\");");
    assert!(
        forbidden_totaling(code(&unlicensed), "", None).is_some(),
        "an after-chained `expect` with NO term-5 tag must RED"
    );
    // and the tag-alphabet mapping the real arm uses answers `None` for a tag
    // naming no warrant kind, so the two halves of the carve-out agree.
    assert_eq!(
        tag_warrant(&format!("{ctrl} read 1a | absence=false | seat")),
        None,
        "a tag naming no term-5 warrant must license nothing"
    );
    assert_eq!(
        tag_warrant(&format!("{ctrl} read 5-K | warrant: a guard")),
        Some(Term5Warrant::KindWarrant)
    );
    assert_eq!(
        tag_warrant(&format!("{ctrl} read 5-P | 3c re-adjudicates")),
        Some(Term5Warrant::PhaseOrdering)
    );
    // (ii) THE PAIRED POSITIVE: the same site WITH a named `5-K`/`5-P` warrant
    // MUST PASS, or the arm is satisfied by a predicate that reds every
    // assert-present site and the three real ones are false reds.
    assert!(
        forbidden_totaling(code(&unlicensed), "", Some(Term5Warrant::KindWarrant)).is_none(),
        "a LICENSED assert-present site (named 5-K/5-P warrant) must PASS — without \
         this positive the arm cannot distinguish a correct predicate from one that \
         reds every term-5 site"
    );
    // (iii) and term 5 licenses an ASSERTION, never a FALLBACK: "5-P is a
    // warrant, not an exemption", so a totaling still reds even when licensed.
    let fallback = format!("        let c = {rd}{dot}unwrap_or(seat);");
    assert!(
        forbidden_totaling(code(&fallback), "", Some(Term5Warrant::PhaseOrdering)).is_some(),
        "a term-5 warrant must NOT license `unwrap_or` — it licenses the assertion \
         and forbids the fallback, exactly as it does at a 5-K site"
    );
    // (iv) POSITION-AWARENESS, the refinement's own discriminator: a totaling of a
    // DIFFERENT `Option` that merely SHARES the line must NOT red. Implemented
    // position-blind, each of these is a false red on a correct site.
    for shared in [
        format!("            state.stack.back().unwrap(){dot}by_default_controller(),"),
        format!("    assert_eq!(copy.unwrap(){dot}by_default_controller(), Some(P0));"),
    ] {
        assert!(
            forbidden_totaling(code(&shared), "", None).is_none(),
            "a totaling of a DIFFERENT Option sharing the line must NOT red: the \
             prohibition's subject is a totaling applied TO the controller read, \
             which on a line means CHAINED AFTER it — {shared}"
        );
    }

    // ---- a reader line narrowing with `map_or(seat, |c| c)` reds on the
    // prohibition list, even though clippy does NOT lint that spelling. This arm
    // is what makes the list independent of the toolchain rather than a
    // restatement of it: clippy closes two of the four identity spellings and
    // this census must close all four.
    let identity = format!("    let s = entry{reader}{dot}map_or(seat, |c| c);\n");
    let half = code(&identity);
    assert!(
        half.contains(".map_or("),
        "the identity totaling must be SEEN"
    );
    assert!(
        READER_NEEDLES.iter().any(|n| call_occurrences(half, n) > 0),
        "and the line must be recognised as naming a reader"
    );
    // AND THE ARM ITSELF MUST RED ON IT. The two assertions above establish only
    // that the fixture reaches the detector's preconditions; neither invokes
    // `forbidden_totaling`, so without this line `has_identity_map_arm` is
    // exercised by NO test and the claim that this census closes all four
    // identity spellings independently of the toolchain is unverified. (The
    // detector was hand-traced correct against both `map_or(seat, |c| c)` and
    // `map_or_else(|| x, |c| c)`; an untested instrument, not a broken one — and
    // an untested instrument is what this line fixes.)
    assert!(
        forbidden_totaling(half, "", None).is_some(),
        "the identity `map_or` totaling must RED through the arm's own predicate, \
         not merely be visible to a fixture assertion"
    );
    // PAIRED NEGATIVE: a NON-identity map arm is the admissible spelling the
    // widened live authorities use, so it must NOT red — else the detector is
    // satisfied by one that reds every `map_or`.
    let non_identity = format!("    let s = entry{reader}{dot}map_or(false, |c| c == seat);\n");
    assert!(
        forbidden_totaling(code(&non_identity), "", None).is_none(),
        "a NON-identity map arm is the admissible narrowing and must NOT red"
    );

    // ---- M1 x DEFINING-MODULE KEY: a `self.controller` read planted in the
    // declaring file OUTSIDE the adjudicated survivors — the members
    // `EXEMPT_DEFINING_MODULE` names, that constant being the adjudicator — is a
    // member, and the key is the ONLY instrument that reaches it — privacy never
    // binds the defining module, so neither phase 2's privatization nor any
    // accessor-keyed walk can see it.
    //
    // STATED AS THE RULE AND NOT AS A CARDINALITY, the third copy of the repair
    // `EXEMPT_DEFINING_MODULE`'s own rustdoc records: this comment read "the
    // three adjudicated survivors" while that constant already named a fourth
    // member. No replacement number is planted, because the survivor set is
    // whatever the constant names at any given commit, and nothing here asserts
    // its size.
    let dm = "        let c = self.controller;\n";
    assert_eq!(
        defining_module_occurrences(code(dm)),
        1,
        "the defining-module key must reach a `self.controller` read"
    );
    // PAIRED NEGATIVE, `M-11`-driven: the receiver qualification is load-bearing
    // INSIDE the declaring file too. A raw `GameObject` write there must NOT join
    // this key, or it carries spurious members plus one spurious raw write.
    assert_eq!(
        defining_module_occurrences(code("        victim_object.controller = PlayerId(0);\n")),
        0,
        "a non-StackEntry receiver must NOT join the defining-module key"
    );
    // and the longer identifier must not be mistaken for the field token
    assert_eq!(
        defining_module_occurrences(code(
            "        self.controller_for_unwidened_representation()\n"
        )),
        0,
        "the bridge's own name is not a field-token access"
    );

    // ---- a raw `entry.controller = p;` planted in a walked root OUTSIDE the
    // declaring file must red on the WIDENED writer key — the arm that proves the
    // writer key walks four roots and not just the declaring file.
    let raw = "    entry.controller = p;\n";
    assert_eq!(
        raw_write_occurrences(code(raw)),
        1,
        "the widened writer key must reach a raw assignment outside the declaring file"
    );
    // class B: the index/chain-aware half a `\\b`-anchored receiver cannot reach.
    let raw_b = "    other.stack[slot].controller = from.controller;\n";
    assert_eq!(
        raw_write_occurrences(code(raw_b)),
        1,
        "class B: an index tail on a `.stack` line is a writer-key member"
    );
    // paired negative: the receiver qualification is load-bearing.
    let not_ours = "    victim_object.controller = PlayerId(0);\n";
    assert_eq!(
        raw_write_occurrences(code(not_ours)),
        0,
        "a raw write on a NON-StackEntry receiver must NOT join the writer key"
    );

    // ---- THE WRITER-KEY VERDICT, which the detection legs above do NOT reach.
    // Detection answers "is this line a member"; the verdict answers "does this
    // member's TAG take the key's single admissible classification". While that
    // verdict lived inline in `every_writer_key_member_goes_through_the_authority`
    // it had no leg at all, and the arm's `failures.is_empty()` was satisfied by
    // an empty population as readily as by a compliant one.
    //
    // THE MANDATORY PAIRED POSITIVE, in the real tree's spelling: the admissible
    // tag yields NO defect. Without it every negative leg below is satisfied by a
    // verdict that reds everything it is shown.
    let writer_tag_ok = format!(
        "{ctrl} write kind-warranted-write | absence=n/a | CR 901.10b planar handoff; the \
         kind guard is the enclosing `matches!` immediately above"
    );
    assert_eq!(
        writer_member_defect(Some(&writer_tag_ok)),
        None,
        "the key's single admissible classification must take NO defect — the mandatory \
         paired positive, without which the negatives below witness nothing"
    );
    // (i) a member with NO tag reds, and reds as its OWN defect: an untagged
    // write and a mistagged one have different repairs, so the screening and the
    // obligation stay separate steps.
    assert_eq!(
        writer_member_defect(None),
        Some(WriterKeyDefect::NoClassification),
        "an untagged writer-key member must red as UNCLASSIFIED"
    );
    // (ii) a member carrying a READ tag reds as the OTHER defect — the shape a
    // write that bypassed the authority would actually take, since the site would
    // still be inside some tagged run.
    let write_read_tagged = format!("{ctrl} read 1a | absence=false | seat");
    assert_eq!(
        writer_member_defect(Some(&write_read_tagged)),
        Some(WriterKeyDefect::NotTheAdmissibleClassification),
        "a writer-key member classified with a READ term must RED"
    );
    // (iii) THE DISCRIMINATING LEG: the needle is the WHOLE tag head and not the
    // bare classification word. A tag that merely MENTIONS `kind-warranted-write`
    // under a different key still reds, so leg (ii)'s pass is not an artifact of
    // the word being absent from it.
    let write_word_only = format!("{ctrl} read 1a | absence=false | not a kind-warranted-write");
    assert_eq!(
        writer_member_defect(Some(&write_word_only)),
        Some(WriterKeyDefect::NotTheAdmissibleClassification),
        "mentioning the classification WORD under another key is not carrying the key's \
         classification — the needle is the whole head"
    );

    // ---- the code-half rule: a needle in a TRAILING COMMENT is not a member,
    // and a needle after a `//` inside a STRING LITERAL still is (fail-closed).
    let in_comment = format!("    let y = 1; {dot}// entry{reader}\n");
    assert_eq!(
        READER_NEEDLES
            .iter()
            .map(|n| call_occurrences(code(&in_comment), n))
            .sum::<usize>(),
        0,
        "a needle in a trailing comment is NOT a member"
    );
    let in_string = format!("    let u = \"http://x\"; let z = entry{reader};\n");
    assert!(
        READER_NEEDLES
            .iter()
            .any(|n| call_occurrences(code(&in_string), n) > 0),
        "fail-CLOSED: a `//` inside a string literal must not truncate the code half"
    );

    // ---- a DEFINITION line is not a call site.
    let def = "pub fn stack_object_controller(state: &GameState) -> Option<PlayerId> {\n";
    assert_eq!(
        call_occurrences(code(def), "stack_object_controller("),
        0,
        "a free function's own definition line is not a call occupancy"
    );
    let call = "    let c = stack_object_controller(state, entry);\n";
    assert_eq!(
        call_occurrences(code(call), "stack_object_controller("),
        1,
        "but a call of it is — the paired positive for the definition exclusion"
    );
}

// THE §(e) STANDING GATE: LEFT TO PARENT-CHARTER 3c, AND WHAT 3c NEEDS FROM HERE.
//
// `phase-3-planner-inputs` §(e): "If phase 3 wants this class gated rather than
// audited by hand, the gate has to be built; it does not exist today." Phase 3-iii
// decided not to build it. A site fails open only on a board that holds an entry with
// no by-default controller, and before 3c no production path builds one:
// `no_undeclared_controllerless_push_authority` reds every
// `StackEntry::combat_damage(` call in a walked root that is neither a declared push
// authority nor a rostered test fixture (its rustdoc names the spellings and positions
// it does not see), `CONTROLLERLESS_PUSH_AUTHORITIES` is empty, and a decoded `null`
// key reaches the engine only through restore or replay, whose admission gates are
// phase 4's. A gate built now would be armed and vacuous, as
// `CONTROLLERLESS_PUSH_AUTHORITIES` is. 3c lands the first production push, so 3c is
// where the gate first has a population to refuse. What a 3c planner needs:
//
// 1. THE HAZARD. A site FAILS OPEN when the absent value satisfies the predicate the
//    site asserts. Two mechanisms, and only two: (i) absence is an ACCEPTED value
//    (`==` with both sides nullable, `!=` / `assert_ne!` against `Some(..)`,
//    `is_none()`, a negated `is_some_and` or `matches!`, a `filter(..).count() == 0`);
//    (ii) absence REMOVES THE SUBJECT (an `if let Some(..)` guarding an assertion, a
//    `filter_map` into `is_empty()` or `all(..)`, a `flatten()` into an emptiness
//    test), so a universal or emptiness claim passes over nothing. Mechanism (ii)
//    changes behaviour silently; (i) mostly weakens tests.
//
// 2. THE EXCLUSION QUESTION IS CENTRALIZED. "Controlled by a seat other than X?" is
//    answered by `types::game_state::controlled_by_other_seat`, whose absent verdict
//    (false) is pinned by `controlled_by_other_seat_answers_false_for_an_absent_controller`.
//    A site that spells the exclusion by hand instead is the shape to look for first;
//    `git grep -n 'controlled_by_other_seat(' -- crates` lists every occurrence, the
//    routed sites among them (it also returns the definition, its tests, comment lines
//    that name it, and this line; read each hit).
//
// 3. THE CLASSIFIER, which partitions GREP LINES, NOT SITES (`rustfmt` splits one
//    call across lines, so one site can land in two classes, and no class figure is a
//    population). Its class-1 predicate is the free parameter, so it is stated:
//
//      git grep -n -F 'by_default_controller()' -- crates client | awk '
//      { line = $0; sub(/^[^:]*:[0-9]+:/, "", line)
//        n = split(line, ch, ""); inq = 0; code = ""
//        for (i = 1; i <= n; i++) { c = ch[i]
//          if (c == "\"" && (i == 1 || ch[i-1] != "\\")) inq = 1 - inq
//          if (!inq && c == "/" && ch[i+1] == "/") break
//          code = code c }
//        in_code = (index(code, "by_default_controller()") > 0)
//        is_str  = (line ~ /"[^"]*by_default_controller\(/)
//        if (!in_code || is_str)                             c = "1-comment-or-constant"
//        else if (code ~ /assert_(eq|ne)!/)                   c = "2-assert"
//        else if (code ~ /\.expect\(|\.unwrap\(\)/)           c = "3-totaling"
//        else if (code ~ /[!=]= *Some\(/)                     c = "4-eq-some"
//        else if (code ~ /is_some_and/)                       c = "5-is_some_and"
//        else if (code ~ /\.filter\(/)                        c = "6-filter"
//        else if (code ~ /\.map\(|\.filter_map\(|\.collect/)  c = "7-derived"
//        else if (code ~ /\.all\(/)                           c = "8-all"
//        else                                                 c = "9-residue"
//        cnt[c]++; total++ }
//      END { for (k in cnt) printf "%-22s %d\n", k, cnt[k] | "sort"
//            close("sort"); printf "TOTAL                  %d\n", total }'
//
//    The total is an identity of first-match-wins, not a closure check: read the
//    cells. The DECISION-BEARING CELL is every assert-class line with no explicit
//    `Some(` comparand:
//
//      git grep -n -F 'by_default_controller()' -- crates client \
//        | grep -E 'assert_(eq|ne)!' | grep -v 'Some('
//
//    Each line it returns needs its comparand traced: one compared against a literal
//    `None`, or against a value built from literals, asserts absence and does not fail
//    open on it; one compared against another `Option`-returning read can (`None ==
//    None`). The reader key's own population and its tags are this file's arms; this
//    classifier is the wider grep a standing gate would start from.
//
// 4. THE PER-TERM LEGS ARE THE GATE'S PER-SHAPE PROOF. Phase 3-iii drove terms 1a,
//    1b and 2 and both riders against an entry with no by-default controller (5-K is
//    argued from its guards, 5-P is unreached, term 6 is structural); a gate should
//    generalize those legs over the sites 3c's push makes reachable, not replace them.

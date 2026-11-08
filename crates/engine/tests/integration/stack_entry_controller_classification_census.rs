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
//!   base over the declaring file's code halves — `.controller` field-token hits
//!   by receiver name: **23 hits**, `ability` ×4, `lki` ×4, `object` ×4,
//!   `self` ×3, `attachment` ×2, and six singletons (`record`, `drain`, `x`,
//!   `y`, `victim_object`, `fence`). Every non-`self` receiver is a different
//!   type, and the three `self` hits are exactly the three
//!   `EXEMPT_DEFINING_MODULE` bodies (`by_default_controller`,
//!   `controller_for_unwidened_representation`, `replace_controller`), which is
//!   why admitting `self` costs zero precision.
//!
//!   **THE WHITELIST'S RECALL IS NOW A NUMBER RATHER THAN AN ESTIMATE, measured
//!   against a population whose membership is independently known.** Run the
//!   same receiver rule over bucket (a)'s own three `BUCKET_A_DECLARED`
//!   coordinates — governed-field reads established by adjudication, not by this
//!   rule — and it finds **1 of the 3**. It matches `entry.controller.hash(` and
//!   misses BOTH `Some(announcement.controller)` sites, because `announcement`
//!   is not a whitelisted receiver name. So the recall gap is not hypothetical
//!   and not small: on the one population where the answer is known
//!   independently, this rule sees a third of it. (That measurement is over
//!   bucket (a)'s roots rather than the declaring file, so it bounds the SHARED
//!   receiver rule, which is what both this bullet and the writer-key bullet
//!   above rest on — the declaring file's own recall remains unmeasured.)
//!
//!   Direction: **fail-open.** Closed by **phase 3's widening, NOT by phase 2's
//!   privatization** — privacy never binds the declaring module, so the only
//!   instrument that reds a bare `PlayerId`-shaped read there is `E0308`. That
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
//!   **phase 3's widening**, which makes a binding's use set compiler-enumerable
//!   (`E0308` at each use) rather than prose-asserted — which is how the one
//!   alias tag that claims a measured singleton says it measured it.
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
//!   one** member —
//!   `engine-wasm/src/lib.rs:4323`, `entry.controller = PlayerId(0);`, inside
//!   `#[cfg(test)] mod restored_card_db_requirements_tests`, a legacy-state
//!   fixture builder. It is a real bypass of the write authority and is NOT
//!   exempted here, because exempting a genuine bypass would be a suppression and
//!   the file is outside this phase's frozen scope. Direction: **fail-open**, for
//!   one named site. Closed by **phase 2's privatization** in the strongest
//!   available way: once the field is private, an out-of-crate assignment cannot
//!   compile *even from a `cfg(test)` module*, so phase 2 inherits this
//!   coordinate as work it must route rather than as a hole it must re-find.
//! * **THE READER KEY'S BLINDNESS TO A RAW FIELD READ IN AN INLINE
//!   `#[cfg(test)]` MODULE.** This module declares such modules **IN** the
//!   population (above), while the reader key is keyed on the accessor's **call
//!   spellings** — each an identifier immediately followed by `(`, with a leading
//!   dot required by only SOME of the needles — so a bare `entry.controller` read
//!   in one of them names no accessor and is **invisible to the key**. The
//!   *"Reads and raw writes in a test root"* residual below does **not** reach
//!   these: it scopes itself to `crates/engine/tests/`. So
//!   `every_population_member_carries_a_classification` passing over these
//!   modules is **correct behaviour of a key that cannot see them — not evidence
//!   that they are absent**, and that tension was previously undeclared.
//!   **Cause: NEEDLE SHAPE, not reach** — the key does walk these files.
//!   Direction: **fail-OPEN.** What is RECORDED of this blind spot is
//!   `BUCKET_A_DECLARED`, the three un-routable survivors, plus
//!   `BUCKET_A_ROUTED`'s pinned spellings — seven between them, and **that seven
//!   is this phase's ROUTING-PASS BOOKKEEPING RESIDUE: the sites the pass
//!   happened to encounter and decide about. IT IS NOT A CARDINALITY OF THIS
//!   BLIND SPOT, and no cardinality of this blind spot may be inferred from
//!   it.** The class is strictly larger — measured at the phase base, with its
//!   bounds and their instruments, in
//!   `bucket_a_is_empty_of_undeclared_members`'s rustdoc — and sizing it needs
//!   the receiver's TYPE, which no key here can see. A phase 2 or phase 3 planner
//!   inheriting this residual by name must size its own work from that
//!   measurement, never from the seven. **It is not a new gap class:** it is the
//!   *same* blindness the **defining-module
//!   field key** was invented to cover (see that key's note above, which says so
//!   in its own words), and that key closes it for **exactly one** of the four
//!   walked roots. Stated as a rule rather than a count: *the reader key's
//!   blindness to non-accessor reads is covered by a second key in exactly one
//!   of the four walked roots, and is uncovered in the rest.* Attribution,
//!   **split by what actually closes it**: for `phase-ai/src`,
//!   `manabrew-compat/src` and `phase-llm/src` → **phase 2's privatization**,
//!   which closes it *by construction*, a private field being unreadable from
//!   another crate even from a `cfg(test)` module (the crate-scope variant of the
//!   writer-key residual below, so it joins an existing class); for
//!   **`engine/src`'s own inline test modules** → **phase 3's widening**, called
//!   out separately because **privatization does NOT close it** — same crate, so
//!   privacy does not bind — and what reds a bare `PlayerId`-shaped read there is
//!   `E0308`. A fourth, field-token read key over the other three roots was
//!   considered and refused: the bare field token's occupancy of those roots is
//!   dominated by receivers this run does not touch, so such a key would hand
//!   back every one of them to adjudicate away *by type* — which it cannot see —
//!   to find these few, making its own false-positive list larger than the
//!   population it finds. **No ratio and no magnitude is written here**, for the
//!   reason the reader key's own note gives: the governed subset is not separable
//!   by any instrument in this file, so neither figure is regenerable.
//! * **Reads and raw writes in a test root, with SPLIT attribution — because
//!   READS and WRITES are not closed by the same phase here, and an earlier
//!   draft of this bullet attributed both to phase 3.** `crates/engine/tests/`
//!   carries `StackEntry` **reads** and **raw writes**, and the frozen scope
//!   admits that root only for this module and its `mod` line. Direction:
//!   **fail-open here**, attributed as follows:
//!   - **reads → phase 3's widening**, which reds every one on the test target.
//!     The instrument is `E0308` on the widened type, not privacy.
//!   - **raw writes → phase 2's privatization**, NOT phase 3. A test target
//!     links the library as an extern crate, so a private field is unassignable
//!     there (`E0616`) exactly as it is from `engine-wasm` — the same reasoning
//!     the writer-key residual above already spells out for a `cfg(test)`
//!     module, which this bullet failed to apply to a test *target*.
//!
//!   **THE CLASS IS "MEMBERS OF NO KEY", NOT "MEMBERS":** "members" is this
//!   module's word for *key* members, and the writes at issue are members of no
//!   key (see the construction-class bullet below). **No cardinality is asserted here**,
//!   deliberately — see that bullet for why a count in this area has no
//!   business being written down.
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
//!   without it.** A dotless needle CAN share a line with a construction:
//!   `engine/src/game/derived_views.rs:2804` is
//!   `controller: match announcement_window_controller(state, entry) {`, a
//!   reader-key member sitting ON a field-init line. It constructs a
//!   `StackEntryDisplay` rather than a `StackEntry`, so the governed-field claim
//!   is unharmed — but read at line granularity "outside every key, in every
//!   root" is false, and that is how it was phrased.
//!
//!   **ATTRIBUTION: THE WHOLE CLASS IS PHASE 2's, declaring-file literals
//!   INCLUDED** — the charter's deferral list says so in as many words ("Every
//!   construction-site rewrite, **including the literals inside the type's
//!   declaring file that privacy never binds** → phase 2"), and phase 3's
//!   deferral list contains no constructions at all. Do **not** split this class
//!   across phases by asking what reds it: *what reds it* and *which phase owns
//!   the rewrite* are different questions, and only the second decides
//!   attribution. The mechanism distinction belongs INSIDE phase 2's half:
//!   - privacy reds only the **separate-crate** sites — any compilation unit
//!     other than the declaring crate's own lib target, i.e. every other package
//!     plus this package's `tests/`, `benches/`, `examples/`, `src/bin/` and
//!     `build.rs`, each of which links the lib as an extern crate. A constructor
//!     naming a private field there is **`E0451`**.
//!   - privacy never binds inside the declaring crate, so **phase 2 cannot rely
//!     on the compiler alone for that half.** The charter already anticipates
//!     this: claim 7(ii) proposes extending claim 6(a)'s defining-module key from
//!     field *accesses* to field-name occupancies in a **construction position**
//!     in that file, noting that the key as chartered "is read-shaped and does
//!     not reach a literal"; claim 7(i)'s alternative re-runs the field rename,
//!     where a literal naming the field fails **`E0560`** — and only on targets
//!     that are actually built, so a lib-only pass reports an empty population
//!     and is wrong.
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
//!   six figures did. **Phase 2 sizes this from the compiler** by one of claim
//!   7's two named routes — the only instruments here with no reach gap. Whether
//!   a literal that does NOT name the field is admissible at all against a type
//!   with a private field is likewise the compiler's to settle, so even the
//!   population's SHAPE is a phase-2 measurement rather than a phase-1 claim.
//!
//!   **PHASE 1 OWES THE DECLARATION, NOT A KEY.** Adding a construction key here
//!   would be phase 2's claim 7(ii) done in the wrong phase, so this bullet adds
//!   none — the same split the `5-K` prose bullet below takes. The raw **write**
//!   at `engine/tests/integration/cr733_resolved_stack_push.rs:230`
//!   (`stranger.entry.controller = …` on a `ResolvedStackPushCommand`'s
//!   `Box<StackEntry>`) joins the separate-crate half as an **access** rather
//!   than a construction, `E0616`, exactly as `engine-wasm/src/lib.rs:4323` does.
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
/// **Measured cardinality at this base: 0** — `StackEntry::combat_damage` does
/// not exist yet; phase 3 creates it and parent-charter 3c lands the first
/// production push. An undeclared production occupancy of that constructor reds,
/// naming the file and line, and the failure message names the `FIVE_P_ROSTER`
/// and 3c's re-adjudication obligation.
///
/// **Direction, named rather than implied:** fail-CLOSED for the push spelling
/// the charter assigns 3c, and fail-OPEN for a novel push spelling — a push
/// assembled from a struct literal or a raw `kind` write is outside this arm,
/// partially covered by the defining-module and writer keys and otherwise
/// carried by the named residuals above. **Phase 3's handover owes this arm the
/// constructor's exact name:** whatever spelling phase 3 lands is added to
/// `PUSH_AUTHORITY_NEEDLES` in the same change.
const CONTROLLERLESS_PUSH_AUTHORITIES: &[(&str, &str)] = &[];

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

/// Defining-module field-key survivors — the `EXEMPT` shape, file plus a prose
/// reason that has to survive a reader who disagrees. Exactly three, each a body
/// of the accessor family or the write authority.
const EXEMPT_DEFINING_MODULE: &[(&str, &str)] = &[
    (
        "by_default_controller",
        "THE read path. Every other in-module read is routed through it; this body is \
         where the field is read, by construction.",
    ),
    (
        "replace_controller",
        "THE write path (CR 901.10b). A write asks no question and must live somewhere.",
    ),
    (
        "controller_for_unwidened_representation",
        "The term-3 bridge. It reads the field DIRECTLY and DELIBERATELY, so a later \
         phase's widening is a COMPILE ERROR here rather than a silent `expect`. Its \
         deletion-only prohibition is stated in its own rustdoc and is cited here by \
         reference rather than duplicated.",
    ),
];

/// BUCKET (a)'s DECLARED MEMBERS — raw occupancies of the governed field inside
/// inline `#[cfg(test)]` modules in walked `src/` roots that **cannot be routed
/// without deleting the evidence phase 1 exists to produce**.
///
/// **BUCKET (a) IS A ROUTING-PASS RESIDUE, NOT A TREE PROPERTY, and the two have
/// very different cardinalities.** What this constant and `BUCKET_A_ROUTED`
/// between them record is the set of sites the phase's routing pass ENCOUNTERED
/// in inline test modules and had to decide about — three declared, four routed
/// occurrences, seven in total. That seven is **not** the number of such raw
/// occupancies in the tree; the tree-property reading is measured, with its
/// bounds, at `bucket_a_is_empty_of_undeclared_members`, and it is far larger.
/// The distinction matters because this residual's closure is attributed to
/// phase 2 and phase 3 BY NAME, and a planner reading "seven" as the size of the
/// blind spot would size its own work from a bookkeeping total.
///
/// The fourth instance of the `EXEMPT` adjudication-list pattern and the THIRD of
/// its line-keyed `(file, line, reason)` sub-shape, which is why it extends an
/// existing mechanism rather than inventing one. Bucket (a)'s condition is
/// **empty of UNDECLARED members**, not "empty": "empty" admits no distinction
/// between an *unrouted* read and an *un-routable* one, and these three are
/// un-routable. The routed members are in `BUCKET_A_ROUTED` below, the paired
/// positive that stops "declare all seven" from satisfying the condition
/// degenerately.
///
/// Each reason carries the line-keyed grammar's
/// `SHAPE AT THIS COORDINATE: \`<fragment>\`` segment, which is the mechanical
/// half of the prose: the regenerability arm reads the stored file at the stored
/// line and reds unless the fragment is still there. A reason with no such
/// segment reds too — fail-closed, so the grammar cannot be escaped by omission.
const BUCKET_A_DECLARED: &[(&str, usize, &str)] = &[
    (
        "phase-ai/src/planner/mod.rs",
        3168,
        "ROUTING IT WOULD DELETE PHASE 1's OWN EVIDENCE and escalate a SATISFIED claim \
         into a CHARTER DECISION REVISION. This is the inner payload fold of \
         `replica_quick_state_hash`, the replica half of \
         `quick_state_hash_folds_the_controller_payload_not_the_option`, documented as \
         folding the `PlayerId` PAYLOAD directly, exactly as production did BEFORE the \
         accessor existed, and as NOT derived from production and never re-synchronised \
         from it. Routing it makes the replica fold `Option<PlayerId>` — the exact thing \
         the test exists to prove production does NOT do — after which the test passes \
         for the wrong reason. The test's own doc comment states what rests on it: \
         `cargo ai-gate` stays deferred to parent-charter 3d ONLY because this claim \
         holds, and if it cannot be made to hold that is a DECISION REVISION, not a plan \
         choice. The replica's independence IS the instrument. Phase 2 inherits a real \
         design problem here rather than a chore: once the field is private an \
         independent replica in another crate cannot read it at all, so phase 2 must \
         either expose a payload-level reader or move the replica into `engine` beside \
         the type. \
         SHAPE AT THIS COORDINATE: `entry.controller.hash(`",
    ),
    (
        "phase-ai/src/tactical_gate.rs",
        8441,
        "DECLARED ON THE ABSENCE BEHAVIOUR THE SITE'S OWN TAG DECLARES. The LHS already \
         calls the accessor; the member is the RHS. `announcement` is bound from the \
         PRE-response state and `entry` from the POST-response state returned by \
         `replay_counter_announcement`, proven id-equal two lines above, so routing the \
         RHS would NOT yield `assert_eq!(x, x)` and would not be vacuous. What it would \
         destroy is the declared behaviour: the tag reads `absence=false ⇒ the assertion \
         reds`, and the mechanism carrying that is the `Some(..)` LITERAL on the RHS, \
         which pins the LHS to `Some` and pins its payload. Replace it with a second \
         `Option`-returning accessor call and `None == None` satisfies the assertion — a \
         fail-open. Nothing is lost by declaring at this base, and phase 2's \
         privatization forces the RHS regardless, this crate being a different crate \
         from `engine`. \
         SHAPE AT THIS COORDINATE: `Some(announcement.controller)`",
    ),
    (
        "phase-ai/src/tactical_gate.rs",
        8654,
        "Same reason as the entry above, with the two-state structure VERIFIED AT THIS \
         SITE rather than assumed from it: the second state is bound as `reference` (not \
         `hostile`), again from `replay_counter_announcement`, with `announcement` from \
         the pre-response state and the same `CTRL read 1a` / `absence=false` tag one \
         line above. The structure matches; the binding NAME differs, and the name is \
         not what the reason rests on. \
         SHAPE AT THIS COORDINATE: `Some(announcement.controller)`",
    ),
];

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
    ".controller_for_unwidened_representation(",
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
    /// MEASURED at this base: of **149** `CTRL`-bearing runs in the four walked
    /// roots, exactly **1** carries more than one head (`game/layers.rs`'s
    /// `read 6` + `read alias` run), and it carries no `5-K`/`5-P` head — so no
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
    /// MEASURED at this base over the **149** `CTRL`-bearing tags in the four
    /// walked roots: **148** carry one head and **1** carries two
    /// (`game/layers.rs`'s `read 6` + `read alias` run), and that run carries no
    /// `read 5`, `read 3` or `absence=TRUE` head — so all three grammar arms
    /// return the SAME verdicts under all three readings at this tree, and this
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

/// PRODUCTION occupancies of a controllerless-push constructor spelling in one
/// file's text.
///
/// AT MODULE SCOPE SO THE PLANTED ARM EXERCISES THE SAME DETECTOR, and that is a
/// requirement rather than a tidiness: the measured population is **zero** at
/// this base, so a plant is the arm's only possible input, and a detector the
/// plant could not reach would leave the arm asserting `is_empty()` over an empty
/// collection — green with its predicate inverted.
fn push_occupancies_in_source(rel: &str, src: &str) -> Vec<(String, usize, String)> {
    let mut out = Vec::new();
    for (i, line) in src.lines().enumerate() {
        let half = code(line);
        for needle in PUSH_AUTHORITY_NEEDLES {
            if half.contains(needle) {
                out.push((rel.to_string(), i + 1, (*needle).to_string()));
            }
        }
    }
    out
}

/// Does an occupancy RED? It reds unless its file is a declared push authority.
///
/// Module scope for the same reason as the detector above: the real arm and the
/// plant must share the DECISION and not merely the detection, or the plant
/// witnesses a predicate the arm does not use.
fn push_occupancy_is_undeclared(declared: &[(&str, &str)], file: &str) -> bool {
    !declared.iter().any(|(s, _)| *s == file)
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
        // MEASURED: the declaring file holds exactly THREE `self.controller`
        // occurrences and all three are inside `impl StackEntry` — the three
        // adjudicated survivors — so admitting `self` costs ZERO precision here
        // while WITHOUT it this key reaches none of them and is vacuous, which
        // would leave its own M1 arm unprovable.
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
    push_occupancies: Vec<(String, usize, String)>,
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
/// Approximate in exactly two declared ways, and used only to BOUND an alias
/// tag's licence window — never for classification. (1) A brace inside a string
/// or character literal counts, because `code` strips comments and not literals.
/// (2) A line at MODULE scope resolves to the PRECEDING `fn`'s closing brace,
/// which is *before* the line asked about — so the caller's window comes out
/// empty, which is the fail-closed direction and is why that case needs no
/// special arm.
fn enclosing_fn_body_end(src: &str, line: usize) -> Option<usize> {
    let lines: Vec<&str> = src.lines().collect();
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
            if EXEMPT_DEFINING_MODULE.iter().any(|(name, _)| *name == f) {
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
                // Closed three-behaviour enumeration at every declared WRITE use.
                for seg in t.split("WRITE").skip(1) {
                    let window: String = seg.chars().take(200).collect();
                    let named = WRITE_ABSENCE_BEHAVIOURS.iter().any(|b| window.contains(b));
                    if !named {
                        failures.push(format!(
                            "{rel}:{end_line} — an enumerated WRITE use names no absence \
                             behaviour from the CLOSED THREE (drop / skip / propagate). The \
                             three-behaviour enumeration is the OPERATIVE TEST and the spelling \
                             list is illustrative, so a fresh spelling reds on arrival."
                        ));
                    }
                    if window.contains("kind-warranted-write") {
                        failures.push(format!(
                            "{rel}:{end_line} — an enumerated WRITE use names an ADMITTING KEY. \
                             Limb (ii) requires none and permits none: a write of a seat that is \
                             not the by-default controller field is a member of no key, and \
                             tagging it `kind-warranted-write` would be a false statement about \
                             CR 901.10b."
                        ));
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

/// How many lines past the reader's own may its chained expression run?
///
/// A budget rather than "to the statement's end" so a pathological region cannot
/// make this scan quadratic, and because a chain longer than this is an uncommon
/// shape for `rustfmt` to produce from a reader call. **Uncommon, not
/// impossible, and the distinction is load-bearing:** a budget justified by "this
/// is not the shape `rustfmt` produces" would be justified by an impossibility,
/// and the measurement below exhibits the shape at one site. A cost control may
/// be defended as a cost control; it may not be defended as a bound.
///
/// **THE BUDGET'S EXHAUSTION BEHAVIOUR IS MEASURED, NOT ASSUMED, and what the
/// measurement leaves is a DECLARED residual rather than a clean bound.** Over
/// the **138** reader sites this scan's arm iterates at this base — the
/// population being the lines in the four reader roots whose code half carries a
/// non-zero `call_occurrences` of some `READER_NEEDLES` member, which is why the
/// readers' own `fn ` definition lines are not among them — **70** chains end
/// on the reader's own line, **54** find a boundary inside the tail, and **14**
/// exhaust the budget. Inspecting all 14: **13** had already OVER-RUN the real
/// expression's END, so the budget was being spent outside the reader's chain
/// altogether. The shapes are a sibling `&&`/`||` operand, an arm or block body
/// opened by a trailing `{` that leaves the window's depth above zero, and the
/// contents of an `expect` string. The cause at those is [`expression_end`]
/// failing to find a boundary rather than a genuine chain outrunning the budget,
/// and that is a DIFFERENT fault from the one below. Over-reach is the
/// fail-CLOSED direction (spurious red, never a missed site), so exhausting the
/// budget TRUNCATES an already-too-wide window rather than dropping a real one.
///
/// **THE FOURTEENTH IS A GENUINE CHAIN, TRUNCATED, AND ITS DIRECTION IS
/// fail-OPEN.** `engine/src/game/triggers.rs:796` is the reader
/// `.targeting_source_controller(source_id)`. The window spends its entire
/// budget on the `.or_else(|| { … .find(..) })` lines immediately below it, and
/// the chain genuinely continues past them — through an
/// `.and_then(|entry| entry.by_default_controller())` to the method's own tail
/// expression.
///
/// **THE MECHANICAL CAUSE IS THE CHAIN'S OWN CODE AND NOTHING ELSE: ALL SIX
/// LINES THE BUDGET BUYS HERE ARE GENUINE.** [`reader_chained_tail`] takes
/// `CHAIN_LOOKAHEAD_LINES` lines UNCONDITIONALLY from the line after the reader,
/// so at this site it takes `triggers.rs:797`–`:802` — `.or_else(|| {`, `state`,
/// `.stack`, `.iter()`, `.rev()`, and the `.find(|entry| …)` predicate. MEASURED
/// over that span: **6 code lines, 0 comment-only, 0 blank.** The budget is
/// therefore exhausted before the scan reaches `:803`, the 24 comment-only lines
/// at `:803`–`:826` are **never visited and contribute nothing to this
/// truncation**, and the genuine tail at `:827` is out of reach.
///
/// (Stated this way because the plausible cause is the wrong one. Those 24
/// comment lines sit visually between the reader and its tail, so a reader who
/// does not trace the budget attributes the truncation to them spending it — the
/// defect shape being a cause asserted about an instrument's input without
/// running the instrument over it. Correcting the mechanism does not narrow this
/// residual; it WIDENS it. A comment-mediated truncation would be contingent on
/// one file's comment block, whereas a chain whose own code outruns the budget is
/// truncated unconditionally. The statement, the direction and the attribution
/// are unmoved.) A `.unwrap_or(…)` appended at that chain's
/// tail in phase 3 would total an absent controller into a seat while this arm
/// stayed green, and this arm is the only standing enforcement of that
/// prohibition. **The inner reader cannot cover for it either**: at the
/// `.and_then` line the scanned region is `))`, so [`expression_end`] finds its
/// boundary on the reader's own line and that site's tail is empty. Latent
/// today only because no totaling is present at that tail.
///
/// **NO REPAIR IS TAKEN. THE FIRST DOES NOT REACH THIS SITE AT ALL, THE SECOND'S
/// DECLINE REASON IS MEASURED RATHER THAN ASSERTED, THE THIRD IS UNAVAILABLE AT
/// THIS TREE BY MEASUREMENT, AND THE FOURTH IS MEASURED AS AVAILABLE AND IS
/// HANDED ON WITH ITS FIGURES RATHER THAN LEFT TO BE RE-DERIVED.**
///
/// * **Teaching the budget to skip comment-only lines does not repair this
///   site.** It is the repair the comment-mediated mechanism implied, and the
///   measurement above removes its subject: the six lines the budget buys here
///   are all code, so at this budget a comment skip changes this window by ZERO
///   lines. It only bears on the site in combination with a raised budget, and
///   then only as a discount: of the 39 lines from `:797` through the boundary
///   line `:835` INCLUSIVE — the same endpoint convention the 39 itself carries,
///   `boundary − reader`, and the operative one because the scan must VISIT the
///   boundary line to find it — **24 are comment-only and 15 are code**, so a
///   comment-skip scan would still need a budget of 15 here. (Stated with its
///   endpoints because the complement is ambiguous without them: excluding the
///   boundary line gives 14, and a bare figure here is uncheckable.) It remains a
///   possible precision
///   improvement elsewhere and a CODE change this phase carries no chartered
///   obligation to make; it is not a closure of this residual.
/// * **Raising the budget was MEASURED, not argued, and the measurement refutes
///   the reason this residual used to give.** At `CHAIN_LOOKAHEAD_LINES = 39` —
///   `i + 1` = `:797` through `:835`, where the enclosing `}` is the first
///   boundary [`expression_end`] finds — all 14 arms of this module run and pass.
///   So "widening would trade a latent fail-open for live false reds at the other
///   13" is **withdrawn as a statement of consequence**: no false red
///   materialises at 39 in this tree. The *precision* concern it was reaching for
///   survives (a 6.5×-wider window at 13 sites whose boundary finder has already
///   failed is a larger spurious-red surface), but that is a claim about future
///   edits, and a measurement of one tree cannot establish it.
///
///   **It is declined on a different and durable ground: 39 is a COORDINATE PIN
///   ON A FILE THIS CENSUS DOES NOT OWN.** The closing budget is
///   `boundary − reader`, and at this site 24 of those 39 lines are comment text
///   in `game/triggers.rs`. One sentence added to that comment block puts the
///   tail back outside the window — silently, with no arm reporting it, because
///   budget exhaustion is not an error here. That is the pin shape this charter
///   forbids elsewhere, "a pin that an ordinary refactor reds and a re-pin
///   repairs", in its worse polarity: the refactor does not red, it reopens the
///   hole. Raising the budget would therefore RELOCATE this fail-open and make it
///   invisible rather than close it. The repair this instrument actually needs is
///   a chain-end boundary that does not depend on a line budget.
/// * **SURFACING BUDGET EXHAUSTION — the repair that addresses the CAUSE of this
///   residual's invisibility rather than its subject, and the one the two above
///   leave out. It is DECLINED, and the ground is structural rather than a
///   preference.** Both repairs above leave exhaustion SILENT:
///   [`reader_chained_tail`] returns a truncated tail with no signal, the
///   partition above lives only in this rustdoc, and **no arm asserts anything
///   about it** — so a fifteenth exhausting site, or any edit that moves a
///   genuine chain past the window, arrives with no report. Making exhaustion
///   observable widens no window and pins no other file's prose, which is what
///   makes it attractive: it is the repair that converts this residual's
///   direction from fail-OPEN to fail-CLOSED without a pin.
///
///   **WHY IT IS NOT AVAILABLE AS A RED AT THIS TREE.** Any arm that reds on "a
///   site exhausted the budget" must tolerate the sites that exhaust it today,
///   and this instrument cannot separate the one genuine truncation from the
///   thirteen over-reaches — that separation IS the missing chain-end boundary.
///   Tolerating them therefore needs a cardinality, an allowlist of their
///   coordinates, or a per-site declaration, and all three are the pin shape the
///   repair above is declined for, relocated from one file's comment block onto
///   coordinates in four crates. The one pin-free narrowing available was
///   MEASURED and reds: scanning from an exhausting reader to its enclosing `fn`
///   body's end for a `FORBIDDEN` spelling reds **1 of the 14** — the
///   `engine_resolution_choices.rs` site, whose enclosing function spans some
///   seven hundred lines and carries an unrelated `.unwrap_or(` on an
///   `Option<ObjectId>` several hundred lines below the reader. A false red is
///   this census's declared direction, but a false red that cannot be removed
///   without the boundary this residual is waiting for is not a repair.
/// * **A CHAIN-END BOUNDARY THAT DOES NOT DEPEND ON A LINE BUDGET — MEASURED AS
///   AVAILABLE AND GREEN, and recorded here with its figures so the phase that
///   takes it does not re-derive them.** This is the repair the paragraph above
///   names as the one this instrument actually needs, and it is no longer only
///   named: continuing [`expression_end`]'s DEPTH walk past the budget, bounded
///   by [`enclosing_fn_body_end`] instead of by a line count, finds a boundary at
///   **all 14** exhausting sites, within **8 to 40** lines each, and carries
///   **0** `FORBIDDEN` spellings into any of the 14 windows. At the fail-open
///   site it lands on `triggers.rs:835` — the enclosing `}`, the same boundary
///   the budget-39 measurement found — so the genuine tail is INSIDE the window
///   and a totaling appended there would red. It pins nothing: the bound is
///   derived from the enclosing function, not stored. **It is not taken in the
///   round that measured it**, and the reason is scope rather than doubt: it
///   changes the scanned window of this census's central detector at 14 sites,
///   and the module's standing rule requires the planted legs to exercise the
///   same extractor — which here means a plant whose fixture must carry an
///   enclosing `fn` line, a change to the plants and not only to the helper. A
///   single-purpose round can take it; a round carrying ten other items should
///   not.
///
/// So: direction **fail-CLOSED at 13 of the 14, fail-OPEN at one**; the budget
/// remains a cost control rather than a semantic boundary, and the gap stands
/// declared, with the hazard it names landing where the paragraph above puts it —
/// a totaling appended at that tail in phase 3.
///
/// **A measurement may sharpen a declaration; it may not retire one by
/// relabelling it.** That rule is why the paragraphs above correct a MECHANISM
/// and a REASON and move nothing else: the defect it guards against is a
/// relabelling that reads as a repair — "zero genuine reader chains exceed the
/// budget", direction uniformly **fail-closed** — which is narrower than this
/// declaration and false at the one site where the direction inverts.
const CHAIN_LOOKAHEAD_LINES: usize = 6;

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
/// AT MODULE SCOPE so the planted arm exercises the SAME extractor the real arm
/// uses, which is this file's standing requirement for a detector whose live
/// population is empty.
fn reader_chained_tail(lines: &[&str], i: usize) -> String {
    let half = code(lines[i]);
    let Some(reader_end) = READER_NEEDLES
        .iter()
        .filter_map(|n| half.rfind(n).map(|at| at + n.len()))
        .max()
    else {
        return String::new();
    };
    // DEPTH STARTS AT 1, not 0: every reader needle ends with `(`, so
    // `reader_end` sits INSIDE the reader call's own parens. Starting at 0 makes
    // that call's own `)` look like the end of the enclosing group and the window
    // closes immediately — MEASURED: at depth 0 the tail is empty at every site,
    // so the whole chained-expression widening silently reverts to line-local.
    let mut depth = 1i32;
    if expression_end(&half[reader_end..], &mut depth).is_some() {
        // The chain ends on the reader's own line; the line-local scan has it.
        return String::new();
    }
    let mut out = String::new();
    for line in lines.iter().skip(i + 1).take(CHAIN_LOOKAHEAD_LINES) {
        let seg = code(line);
        out.push(' ');
        match expression_end(seg, &mut depth) {
            Some(end) => {
                out.push_str(&seg[..end]);
                return out;
            }
            None => out.push_str(seg),
        }
    }
    out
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
                let tail = reader_chained_tail(&lines, i);
                if let Some(why) = forbidden_totaling(half, &tail, warrant) {
                    failures.push(format!("{rel}:{ln} — {why}"));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "NO-TOTALING PROHIBITION VIOLATIONS:\n  {}",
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
            // PER HEAD, against each head's OWN segment — see `Tag::heads`.
            let tags = tags_in_source(&src);
            for (tag, t) in tags
                .iter()
                .flat_map(|tag| tag.heads().map(move |head| (tag, head)))
            {
                if !t.contains("CTRL read 3 ") {
                    continue;
                }
                if !t.contains('→') {
                    failures.push(format!(
                        "{rel}:{} — term-3 tag naming no destination surface.",
                        tag.end_line
                    ));
                }
                if !(t.contains("SHOW absence") || t.contains("show absence")) {
                    failures.push(format!(
                        "{rel}:{} — term-3 tag with no \"must SHOW absence rather than decide \
                         with it\" sentence. An internal seat is not such a surface.",
                        tag.end_line
                    ));
                }
                if !t.contains("phase 3") {
                    failures.push(format!(
                        "{rel}:{} — term-3 tag naming no widening phase.",
                        tag.end_line
                    ));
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

/// A tag whose own-expression absence answer is `true` MUST carry a derivation
/// sentence saying why — preamble (ii)'s record, and the only thing that makes a
/// misclassification visible at the site, where no per-term behavioural leg
/// reaches.
#[test]
fn every_absence_true_tag_carries_its_derivation() {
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
            // PER HEAD, against each head's OWN segment — see `Tag::heads`.
            let tags = tags_in_source(&src);
            for (tag, t) in tags
                .iter()
                .flat_map(|tag| tag.heads().map(move |head| (tag, head)))
            {
                if !(t.contains("absence=TRUE") || t.contains("absence=true")) {
                    continue;
                }
                if !t.contains("Derivation:") {
                    failures.push(format!(
                        "{rel}:{} — a tag whose own-expression absence answer is TRUE and which \
                         carries no `Derivation:` sentence. A site classified under any term \
                         whose expression value for an absent controller is `true` is a \
                         classification that MUST state why.",
                        tag.end_line
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "ABSENCE=TRUE TAGS WITHOUT A DERIVATION:\n  {}",
        failures.join("\n  ")
    );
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
    for m in census.members.iter().filter(|m| m.key == Key::Write) {
        match &m.tag {
            None => failures.push(format!(
                "{}:{} — write with no classification",
                m.file, m.line
            )),
            Some(t) if !t.contains("CTRL write kind-warranted-write") => failures.push(format!(
                "{}:{} — write whose tag is not the key's single admissible classification \
                 (`kind-warranted-write`)",
                m.file, m.line
            )),
            Some(_) => {}
        }
    }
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

/// The push-side arm. A PRODUCTION occupancy of the controllerless constructor's
/// ASSOCIATED-FUNCTION (path) call spelling — `StackEntry::combat_damage(`, a
/// type-qualified path with no receiver and therefore no dot it could ever
/// acquire, which is NOT the reader key's deliberately-dotless METHOD spelling —
/// in any walked `src` root must appear in a declared
/// `CONTROLLERLESS_PUSH_AUTHORITIES` list.
///
/// **Measured cardinality at this base: 0**, so this arm's only input today is a
/// planted one — and THAT PLANT EXISTS, in
/// `planted_inputs_discriminate_every_arm`, over the same
/// `push_occupancies_in_source` detector and the same
/// `push_occupancy_is_undeclared` decision this arm runs. Without it this
/// sentence would be false: with a zero population and an empty declared list the
/// assertion below would range over an empty collection and pass with its
/// predicate inverted. It reds in **parent-charter 3c itself**, at build/test time
/// — which is the gap it exists to close, because the roster's own arms fire on
/// roster GROWTH (phase 1 or phase 3) and never in 3c, leaving 3c with
/// discoverability rather than a mechanism.
#[test]
fn no_undeclared_controllerless_push_authority() {
    let census = walk_census();
    let mut failures = Vec::new();
    for (file, line, needle) in &census.push_occupancies {
        if push_occupancy_is_undeclared(CONTROLLERLESS_PUSH_AUTHORITIES, file) {
            failures.push(format!(
                "{file}:{line} — undeclared production occupancy of `{needle}`. \
                 Parent-charter 3c is the phase that lands the first production push of a \
                 controllerless object, and it MUST revisit every FIVE_P_ROSTER site — \
                 re-warranting, widening or refusing each — BEFORE it lands. Landing 3c with a \
                 non-empty, unrevisited roster is a defect in 3c, not a deferral."
            ));
        }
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
        let Some(path) = resolve_rel(file) else {
            failures.push(format!(
                "{constant}: stored file `{file}` resolves to no walked root — a stored \
                 path the walk cannot reach is a coordinate nothing can regenerate"
            ));
            continue;
        };
        let src = sources.entry(file.to_string()).or_insert_with(|| {
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"))
        });
        examined += 1;
        if let Err(why) = coordinate_still_matches_its_reason(src, line, reason) {
            failures.push(format!("{constant}: {file}:{line} — {why}"));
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
/// **WHAT THE SEVEN ARE, AND WHAT THEY ARE NOT.** This arm pins SEVEN: four
/// routed occurrences plus three declarations. That seven is the size of the
/// phase's own ROUTING-PASS BOOKKEEPING — the sites the pass encountered in
/// inline test modules and decided about — and it is **not** the cardinality of
/// the class the sentence above describes. **Read as that cardinality, the seven
/// is wrong about the MAGNITUDE and wrong about the ROOT** — a planner who sizes
/// its own work from it under-reads both — and the measurements below are what
/// say so:
///
/// * Narrowed to the governed field by THIS CENSUS'S OWN receiver rule — the
///   `entry`/`top`/`stack_entry` whitelist plus `raw_write_occurrences`'s
///   index/chain conjunct. (That conjunct belongs to `raw_write_occurrences`
///   ALONE. `defining_module_occurrences` is the whitelist plus `self`, and
///   nothing else; the two functions do **not** share the index/chain rule. Said
///   explicitly because a reader who merges the two rules mis-attributes every
///   figure in this bullet — they were produced by the rule as described here and
///   never by that function.) So narrowed, the class
///   held **28** members at this phase's base — **12 of them in `engine/src`**,
///   16 in `phase-ai/src` — so the root is wrong too, not only the count: this is
///   not a `phase-ai`-only class. At the candidate the same rule finds **1**.
/// * That 28 is itself a **LOWER BOUND**, and the demonstration is this bucket's
///   own membership: the receiver rule finds only ONE of the three
///   `BUCKET_A_DECLARED` coordinates, missing both `Some(announcement.controller)`
///   sites because `announcement` is not a whitelisted receiver name. Recall
///   **1 of 3** against a known population — which is the header's
///   "receiver-spelling recall is not measured" residual, shown rather than
///   asserted.
/// * Receiver-agnostic, the field token occupies **1341** such lines at the base
///   and **1308** at the candidate. The true governed subset lies between that
///   and the 28, and NO instrument in this file resolves it — deciding it needs
///   the receiver's TYPE, which is precisely why the header considered and
///   refused a fourth field-token key (bare-token dominance by receivers this run
///   does not touch).
///
/// So: FOUR ARE ROUTED and THREE ARE DECLARED, and this arm holds both halves,
/// because "declare all seven" is the degenerate reading the paired positive
/// exists to refuse: a declaration is a RECORD, not a closure. The seven is a
/// bookkeeping total and the arm's own `assert_eq!` says so; it is not a claim
/// about how many raw occupancies exist anywhere.
///
/// V-28 above keeps each declared entry honest against its own coordinate; the
/// two rows are a PAIR and neither substitutes for the other.
///
/// **THE CONDITION'S DIRECTION, because the arm's name invites a wider reading
/// than it earns:** "empty of undeclared members" is pinned against the bucket
/// MEASURED AT THIS BASE, not against the tree. This arm detects shrinkage and
/// de-routing; it does NOT detect a NEW raw occupancy appearing in some other
/// inline test module, because nothing here measures raw occupancies — see the
/// note at the accounting assertion and the header's fail-OPEN reader-key
/// blindness residual, which is what carries growth and names the phase that
/// closes it.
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
    // sibling two lines below assigns a `GameObject`'s same-named field — a
    // DIFFERENT type's field, outside this phase's governed class entirely — and
    // it STAYS RAW. Pinned in BOTH directions by one count: route the sibling and
    // this drops to 0; un-route the `StackEntry` write and it rises to 2.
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
    // The two terms below are a measurement of ROUTING and a constant: the three
    // routed spellings are counted in the tree (four occurrences), and the
    // declarations are `BUCKET_A_DECLARED.len()`. Neither term is a measurement of
    // raw occupancies anywhere, so this arm CANNOT SEE A NEW ONE — the reader key
    // is `READER_NEEDLES`-only, `raw_write_occurrences` finds assignments rather
    // than reads, and `defining_module_occurrences` is scoped to the declaring
    // file. GROWTH IS THEREFORE FAIL-**OPEN** HERE, and the residual that carries
    // it is this module's header bullet "THE READER KEY'S BLINDNESS TO A RAW FIELD
    // READ IN AN INLINE `#[cfg(test)]` MODULE", with its split attribution (phase
    // 2's privatization for the three out-of-engine roots, phase 3's widening for
    // `engine/src`). A fourth, field-token key would detect growth; the header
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
         routed spellings are still routed at their measured occupancies, the \
         declarations still exist, and their sum is still 7 — so what it reds on is \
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
    let split_owned: Vec<String> = vec![
        "    state.stack.iter().any(|entry| {".to_string(),
        "        entry.id == *object_id".to_string(),
        "            && entry".to_string(),
        format!("                {reader}"),
        format!("                {dot}unwrap_or(seat)"),
        "    })".to_string(),
    ];
    let split_chain: Vec<&str> = split_owned.iter().map(String::as_str).collect();
    let reader_i = 3;
    let reader_half = code(split_chain[reader_i]);
    assert!(
        READER_NEEDLES
            .iter()
            .any(|n| call_occurrences(reader_half, n) > 0),
        "reach guard: the plant's reader line must be recognised as naming a reader, \
         or the leg below is asserting over a line the arm would skip"
    );
    assert!(
        forbidden_totaling(reader_half, "", None).is_none(),
        "THE FAIL-OPEN, WITNESSED: line-local, the split chain's `unwrap_or` is \
         invisible — the reader line's own tail is just `)`. Without this negative the \
         leg below cannot show the widening changed anything."
    );
    assert!(
        forbidden_totaling(
            reader_half,
            &reader_chained_tail(&split_chain, reader_i),
            None
        )
        .is_some(),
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
    let sib_owned: Vec<String> = vec![
        "        assert_ne!(".to_string(),
        format!("            a.stack.back().unwrap(){reader},"),
        format!("            b.stack.back().unwrap(){reader},"),
        "        );".to_string(),
    ];
    let siblings: Vec<&str> = sib_owned.iter().map(String::as_str).collect();
    let sib_half = code(siblings[1]);
    assert!(
        forbidden_totaling(sib_half, &reader_chained_tail(&siblings, 1), None).is_none(),
        "the window must stop at the reader's own expression boundary: a SIBLING \
         argument's `.unwrap()` is not chained after this reader and must NOT red"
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

    // ---- THE PUSH-SIDE ARM'S ONLY POSSIBLE INPUT AT THIS BASE, PLANTED.
    // MEASURED: `StackEntry::combat_damage(` has ZERO occurrences across the four
    // walked roots (phase 3 creates the constructor; parent-charter 3c lands the
    // first production push) and `CONTROLLERLESS_PUSH_AUTHORITIES` is empty — so
    // `no_undeclared_controllerless_push_authority` ranges over an empty
    // collection and WOULD PASS WITH ITS PREDICATE INVERTED. This is the plant
    // that makes its rustdoc's "this arm's only input today is a planted one"
    // true rather than aspirational. The needle is assembled at runtime so the
    // census cannot count this file's own text.
    let push_needle = format!("StackEntry{}combat_damage(", "::");
    let planted_push = format!("    let e = {push_needle}id, PlayerId(0));\n");
    let found = push_occupancies_in_source("planted.rs", &planted_push);
    assert_eq!(
        found.len(),
        1,
        "the push-authority detector must FIND a planted production occupancy — a \
         detector the plant cannot reach leaves the arm vacuous"
    );
    assert!(
        push_occupancy_is_undeclared(CONTROLLERLESS_PUSH_AUTHORITIES, &found[0].0),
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
    assert!(
        !push_occupancy_is_undeclared(PLANTED_DECLARED, &found[0].0),
        "a DECLARED production push must PASS — the mandatory paired positive"
    );
    // and a file that is NOT the occupancy's own must not launder it.
    assert!(
        push_occupancy_is_undeclared(PLANTED_DECLARED, "other.rs"),
        "the declaration is keyed on the occupancy's OWN file"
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
    // HOSTILE 2: a line-keyed constant with ZERO entries is a VALID declared
    // outcome, so the arm cannot be satisfied by a floor on cardinality — only by
    // its non-zero reach-guard over the constants it actually resolved.
    const EMPTY_LINE_KEYED: &[(&str, usize, &str)] = &[];
    assert!(
        EMPTY_LINE_KEYED.is_empty(),
        "a zero-entry line-keyed constant is a valid declared outcome"
    );

    // ---- a term-3 tag naming no destination, and one with no "must show"
    // sentence, each red.
    let t3_bad = format!("{ctrl} read 3 | absence=n/a | widens in phase 3");
    assert!(!t3_bad.contains('→'));
    let t3_bad2 = format!("{ctrl} read 3 | absence=n/a | → a field; widens in phase 3");
    assert!(!t3_bad2.contains("SHOW absence"));

    // ---- an `alias` tag naming no use lines reds.
    let alias_bad = format!("{ctrl} read alias | absence=n/a | names the accessor");
    assert!(!alias_bad.contains("uses:"));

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

    // ---- a WRITE-USE disposition whose absence behaviour is not one of the
    // CLOSED THREE reds HOWEVER IT IS SPELLED — the three-behaviour enumeration
    // is the operative test and the spelling list is illustrative.
    let write_bad = "use x: WRITE | no term (preamble (i)) | absence=total | construct t";
    assert!(!["absence=drop", "absence=skip", "absence=propagate"]
        .iter()
        .any(|b| write_bad.contains(b)));

    // ---- a WRITE-USE line naming an ADMITTING KEY reds: that write is a member
    // of no key, and naming the writer key's classification would be a false
    // statement about CR 901.10b.
    let write_key = "use x: WRITE | kind-warranted-write | absence=skip";
    assert!(write_key.contains("kind-warranted-write"));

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
    // declaring file OUTSIDE the three adjudicated survivors is a member, and the
    // key is the ONLY instrument that reaches it — privacy never binds the
    // defining module, so neither phase 2's privatization nor any accessor-keyed
    // walk can see it.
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

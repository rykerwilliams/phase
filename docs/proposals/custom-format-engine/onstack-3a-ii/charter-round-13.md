# Phase Charter (round 8) — Phase 3a-II, "Controller privatization"

**Mode:** `/engine-planner` charter mode. **Round 6 revises**
`phase-charter-FROZEN` (1519 lines / 102106 B, md5
`3f38769f9c68ada8471fd88e44ebb2b2` — all three figures verified against disk
before reading) against the run's own process record `phase-fit` **Entry 28**, the
phase-1 executor's halt and its adjudication. **No charter review round produced
it**: it answers a foreclosure measured during *implementation*, not a reviewer
finding, which is why it reopens a frozen artifact at all. Also read for this
round: `phase-charter-rationale`; `phase-1-plan-round-6` §10.3 (the three
admissible warrant shapes) and §10.5 (the no-totaling prohibition);
`phase-1-measurements-round-6`; the parent charter's §9 "Phase 3a-II" paragraph
and §4 matrix; and the worktree itself at `85a8d7ee5` — every assertion this
round adds was re-measured there rather than inherited from Entry 28. It was
produced by assertion-guarded replacement over the frozen file, so every line
round 6 does not name is byte-identical.

Rounds 1–5's provenance, carried forward verbatim: **revision of**
`phase-charter-round-4`
(1446 lines / 95949 B, md5 `9716276c33946e774a1172c8cc29a843` — all three figures
verified against disk before reading) against `charter-review-round-4`
(797 lines / 49991 B, md5 `8ce0a9806e6c7604b20f27008751e79e`; 2 findings —
F1 decision, F2 review-only with replacement text and measurement supplied).
`charter-review-round-1` through `charter-review-round-3`, `phase-charter`,
`phase-charter-round-2` and `phase-charter-round-3` read for history;
`phase-charter.concurrent-transcription` (known-lossy) and `phase-fit` (working
note) not read as artifacts. **No phase has been accepted and no candidate has
landed** — phase 1's executor was dispatched once, at the new base, and returned
without a commit or a source edit ("What round 6 changed" below) — so all four
phases remain fully revisable.

**Round 6 is a decision revision, not a re-charter.** It resolves one foreclosure
the phase-1 executor hit and the minimum set of corrections that foreclosure
implies. The partition, every phase goal, the six-term vocabulary other than
term 5's warrant-kind axis, the no-totaling prohibition, the deferral
attributions and every phase's verification plan are carried forward unchanged.
What changed is listed in the round-6 record below and nowhere else.

**Companion artifacts.** The rationale is carried by **two** sibling files, both
current: `phase-charter-rationale` — round 4's file, carrying what was round 3's
rejected-candidates table, §8 and §9, unchanged since round 4 — and
`phase-charter-round-7-rationale`, which records the decision revision's
reasoning and its non-edits and supersedes `phase-charter-round-6-rationale` (it
is that file with round 6's review findings discharged). The two cover different
content; neither restates the other. One judgement recorded in the round-7
companion belongs in this file too, so that a planner following this pointer
cannot miss it: **term 6's escalation trigger below is knowingly over-broad.** It
still reads "no **kind** warrant licenses term 5", so a term-6 candidate that
**5-P** could license escalates anyway. That stands as written, deliberately,
because over-broad escalation is **fail-closed** — it routes the judgement to a
decision revision rather than letting a plan take 5-P for a propagation site on
its own authority — and tightening it in the round that introduced 5-P would have
widened 5-P's reach. This file carries frozen decisions only. Pointers below name
the rationale section rather than restating it.

**Parent charter:** `docs/proposals/custom-format-engine/COMBAT_DAMAGE_ON_STACK.md`
§9 "Phase 3a-II" (scope), §4 wire-emission matrix (Bump #1 assigned here and
nowhere else), §6 (the `cargo ai-gate` deferral).

**Run base:** worktree `/home/rajah/git/phase/.claude/worktrees/onstack-3a`,
branch `engine/onstack-phase-3a-ii`, **`PHASE_BASE_SHA 85a8d7ee5`** (rounds 1–5
were written against `f74b069c0`, which the run rebased onto `upstream/main`
before phase 1's executor dispatch), tree clean. No source file was edited to
produce this charter, in any of the six rounds.

**Every line number in this charter is a stale snapshot. Symbol names, function
names and the vocabulary's term labels are the authoritative coordinates** — the
rebase moved the declaring field alone by roughly four thousand lines, and nine of
nine load-bearing coordinates measured at the old base pointed at unrelated code
at the new one. A later phase's planner re-derives every coordinate at its own
base and never edits to a line number carried from here.

**Partition:** **four phases**, linearly ordered. Unchanged from round 2.
Round 2's review re-derived all four figures exactly and reported that none of
its findings was a partition finding; rounds 3 and 4 both concurred §6 on
measurement and did not re-litigate the partition — round 4 re-arguing the
conjunction against each of that round's repairs rather than accepting a
count-neutrality claim. This round does not re-litigate it either, and my own
probing did not refute it.

---

## What charter round 13 changed — a minimal two-edit repair: one referent fixed, one false sentence corrected, no decision re-taken

**A naming note first, because the two numbering sequences collide here as they did
at the previous number.** There is a **charter round 13** — this one — and a separate
forthcoming **plan round 12**. Every reference in this section is written **"charter
round 13"** in full, never "round 13" bare, and so is every phrase this round adds to
the body. Earlier record sections keep their own labels byte-identical; a reader
resolving a bare "round N" below reads it as a charter round, which is what it has
always meant in this file.

**Input:** `phase-charter-round-12` (2977 lines / 211637 B, md5
`722b1374b9c609769bb4ab4efd36e3ed` — all three figures verified against disk before
reading), revised by assertion-guarded replacement so every line this section does
not name is byte-identical. Also read for this round: the charter-mode re-review of
charter round 12 (**zero blocking**, one material referent finding and one false-
sentence finding, neither touching a decision, a disposition, an obligation in force
or any phase boundary), `phase-charter-round-11` (2715 lines / 191465 B, md5
`fb4831c2e0d99778571931365312e22d`) for the history the second repair restates,
`phase-1-plan-round-11` (md5 `ad7adf26408db3566ba4a6d5da815cad`) and
`phase-1-measurements-round-11` (md5 `df1d6d887543954ea8984c1893fb2dab`) as
**read-only** context, `phase-fit` Entries 43–57 — the last of which is this round's
dispatch, while Entry 47 carries the measured subject-class axis D1 turns on and
Entry 56 is the correction that keeps the routing claim one-way — and the live
worktree at `85a8d7ee5` while an implementation executor held it. Every measurement this round
relies on was re-derived there and at the committed base, read-only. **No source file
was edited**, **no build, clippy, test or cargo command of any kind was run**, and no
git command that mutates anything was issued.

**Charter round 13 takes no decision and re-takes none.** Both user decisions stand
exactly as they were written — the **`delegated`** precondition discharging term 6's
closure obligation where a wrapper's governed-field value arrives solely from an
already-keyed authority, and term 6's **"an absent controller" indexes to the
authority's own subject class**. R2's operative requirement is preserved
**verbatim**: a `delegated` tag's meaning sentence must name "**the subject class the
`None` is indexed to**". Limb (ii)'s "**holds in one of the three shapes**", the
residual's dependency sentence, term 6's escalation trigger, the three closure
shapes, the disposition set **closed at four**, C2's limb-(i) conjunct and its escape
list, C3's anchor, and the S-1 and S-2 arguments are all carried **byte-identical**.

**The two loci charter round 13 edits, named here rather than left to a diff.**

**(D1) The by-default qualifier rule is keyed to the `None`, not to the authority —
the repair that matters.** The rule in R2's bullet read: the qualifier is unavailable
exactly where **the authority's subject class** leaves the governed field's class.
Resolved against the only two sentences in this charter's body that say what an
authority's subject class *is* — term 6's own indexing statement ("the class of
things the authority answers for") and C3's anchor ("the classes of thing the arms of
its body answer for") — that bare phrase is **value-keyed**, and so read the rule is
**false of a tag the phase-1 candidate already carries in the tree**. A delegating
authority that applies no zone filter takes its *value* from an object row in any
zone, so its value-keyed subject class **leaves** the governed field's class, while
the sentence its tag carries keeps the by-default qualifier. The rule as phrased
therefore **forbade the qualifier to a tag that is carrying it** — the opposite of
what the bullet's own correlation concludes a few sentences later, where the keying is
already stated ("**the correlation is on the subject class of the `None`, not of the
value**") and where the gloss that follows the rule is already `None`-keyed. Two
sentences added in the same round pulled against each other on one phrase's referent,
inside the repair whose whole purpose was to make this determinate for an executor at
a re-tag. **The repair names the `None` in the rule itself**: the qualifier is
unavailable exactly where **the subject class of the authority's `None`** leaves the
governed field's class. Rule, anchor and correlation now name **one** referent.
**C3's anchor is untouched** — its refusal of self-certification is doing real work
for `terminal`, `keyed` and `local`, and scoping the anchor to the obligation's test
was the alternative this round deliberately did **not** take, precisely because the
anchor is settled text and the weaker reading of it would cost more than the phrase
it would save. Nothing else in the bullet moves: the operative requirement, the arity
argument in both directions, the one-way routing claim and the explicit refusal of
the biconditional form are all carried byte-identical.

**(D2) One sentence about round 11's record section is corrected, because it was
false.** The sentence claimed that round 11's **record** describes R2's rationale in
the arity-keyed form C1 re-keyed and the `delegated` re-check in the single-conjunct
form C2 repaired, and that both were true of round 11. Measured over round 11's
record section as carried in this file, neither piece is there: the arity-keyed
explanation and its multiplicity vocabulary do not appear, and phase 3's limb-(i)
re-check is not described at all — that record describes R2 only at the level of
**what a `delegated` tag's meaning sentence must name**, and its R5 and M-1 entries
describe phase 3's term-6 leg **opening**, not limb (i)'s conjuncts. Every one of
those searches carries a **positive control on the same span**, so each zero is a
genuine negative rather than a dead instrument; the one apparent hit for a re-check
is the substring inside "pre-checkpoint" and is not a mention, and the one apparent
hit for a second conjunct belongs to term 6's **escalation trigger**, not to limb (i).
Both pieces lived in round 11's **body**, which charter round 12 replaced — so the
sentence attributed to byte-identical **history** precisely the text that is not
byte-identical. The repair says which text carried which form, and leaves the
convention's own statement and the reader instruction that closes it byte-identical.

**This is the one place charter round 13 edits a prior round's record section**, and
it is a deliberate, named exception to the standing convention stated immediately
above the corrected sentence: a record section is carried byte-identical **as a record
of its own round**, but a sentence that is false *about the round it describes*
records nothing, and is repaired rather than carried. Every other record section in
this file, the remainder of charter round 12's included, is byte-identical.

**Invariants, re-measured in this round rather than inherited from the previous one.**
The partition is **four** phases, linearly ordered, with every phase goal, scope-path
set, verification plan and deferral attribution unchanged; the vocabulary is **six**
terms and **no seventh question is opened**; terms 1–5, the `5-K`/`5-P` axis, the
no-totaling prohibition and claim 6(a)'s three keys are unamended; the three closure
shapes are byte-identical and the disposition set is still **closed at four**. The
sorted-unique set of CR references is **unchanged from charter round 12** — this round
adds no rule citation and removes none — and the standing refusals are untouched: the
layer-series rule is not authority for any absence decision in this charter, and the
narrowing-authority rule is carried as a concept and as preserved existing in-code
annotations only. **No new text in this round carries a line number or a site
cardinality**, checked with positive controls on both greps so a zero is a genuine
negative rather than a dead instrument. Scope entries remain literal paths or
directories with no globs. No plan deliverable is named anywhere in this file; the
phase-1 plan and its measurements annex are different artifacts and charter round 13
does not edit them.

**Deliberately unspent, carried byte-identical, and recorded here so the next reader
does not re-find them as new.** The H1's "(round 8)" provenance label, as rounds 9
through 12 also carried it. The "with nothing reding" typo, wherever it appears. The
carried `targeting_source_controller` coordinate and the `.then_some(entry.controller)`
expression in phase 3's leg, which are **exact at this base**; the live worktree's
`.and_then(|entry| entry.by_default_controller())` is the executor's **uncommitted**
candidate, not drift in this file. And charter round 12's record section restates
D1's rule in the bare, pre-repair form, which is carried as history under the
convention just named — **the body above is the obligation in force**.

**The `delegated` machinery remains entirely prospective.** No term-6 tag in the tree
declares `delegated`; every one carries one of the other closure shapes, and none of
them is committed at this base. D1 therefore costs no tag its sentence. That is also
exactly why the phrasing had to be fixed now rather than at a re-tag: the rule will
first be read by an executor who has no instance to compare it against, and who will
quote the rule sentence rather than reconstruct it from the correlation two
paragraphs down.

---

## What charter round 12 changed — a small repair round: three material gaps closed, two arguments made, no decision re-taken

**A naming note first, because two numbering sequences collide at this number.**
There is a **charter** round 12 — this one — and a separate forthcoming **plan**
round 12. Every reference in this section is written **"charter round 12"** in full,
never "round 12" bare, and so is every sentence this round adds to the body. Earlier
record sections keep their bare "round N" labels byte-identical; a reader resolving
a bare "round N" below reads it as a charter round, which is what it has always
meant in this file.

**Input:** `phase-charter-round-11` (2715 lines / 191465 B, md5
`fb4831c2e0d99778571931365312e22d` — all three figures verified against disk before
reading), revised by assertion-guarded replacement so every line this section does
not name is byte-identical. Also read for this round: the charter-mode re-review of
round 11 (**zero blocking**, three material gaps, two unmade arguments), `phase-fit`
Entries 43–54 — **Entry 47 is load-bearing for the first repair below** and Entry 54
for its supporting correlation — `phase-1-plan-round-11` (md5
`ad7adf26408db3566ba4a6d5da815cad`) and `phase-1-measurements-round-11` (md5
`df1d6d887543954ea8984c1893fb2dab`) as **read-only** context, and the live worktree
at `85a8d7ee5` while an implementation executor held it. Every measurement this
round relies on was re-derived there and at the committed base, read-only. **No
source file was edited**, **no build, clippy, test or cargo command of any kind was
run**, and no git command that mutates anything was issued.

**Charter round 12 takes no decision and re-takes none.** The two user decisions
round 11 implemented — the **`delegated`** precondition discharging term 6's closure
obligation where a wrapper's governed-field value arrives solely from an
already-keyed authority, and term 6's **"an absent controller" indexes to the
authority's own subject class** — stand exactly as round 11 wrote them, and this
round reopens neither. **R2's operative requirement is preserved verbatim**: a
`delegated` tag's meaning sentence must name "**the subject class the `None` is
indexed to**". What this round repairs is the *rationale* around that requirement,
one conjunct a re-check instantiated while asserting both, one missing anchor, and
two arguments the previous round left unmade.

**The five loci charter round 12 edits, named here rather than left to a diff.**

**(C1) R2's rationale is re-keyed from ARITY onto SUBJECT CLASS — the repair that
matters.** Round 11 explained why the narrower sentence "the same meaning as an
absent **by-default** controller" is unavailable to a `delegated` tag by appealing to
**multiplicity**: "a delegating authority's `None` is the union its rungs produce".
**That explanatory clause reverts to an axis this run has already measured and
refuted.** `phase-fit` Entry 47 is titled "the distinguishing axis is NOT
'multi-source' — it is SUBJECT CLASS", and refutes multiplicity by exhibiting
`announcement_window_controller`, which is multi-source in precisely the same
structural sense and is nonetheless unproblematic **because its zone filter keeps its
subject inside the governed class**. Two independent defects follow and both are
real. **First, the arity-keyed universal is false.** Limb (i) does not require a
second rung — soleness is satisfied trivially by one, and a rung that widens the
subject class is attributed to a *different seat* — so a **single-rung** delegating
authority wrapping `stack_object_controller` has a `None` that is **exactly** "no
by-default controller", for which the by-default sentence would be exactly right and
which the clause as written forbids. **Second, it is not determinate for its own
stated audience.** The clause gave a categorical prohibition first and "the
qualifier's presence or absence is not a test of its own" second; an executor at a
re-tag — the audience R2 names — could read the categorical sentence as binding.
**The repair states one rule:** the by-default qualifier is unavailable **exactly
where the authority's subject class leaves the governed field's class**, and
available where it does not. So stated it covers every term-6 tag now in the tree,
both of the sentences that drop the qualifier, and any future `delegated` tag
whether single- or multi-rung — and it is the rule the landed wording already
follows. The supporting correlation is stated with it, **keyed on the subject class
of the `None` rather than of the value**, because an authority with no zone filter
can take its *value* from an off-zone object row (its own in-code annotation records
that as a known limitation out of this run's bounds) while its **absence** is still
routed solely from the by-default accessor, and the meaning obligation speaks only of
the `None`. The routing claim is stated **one-way**: such a destination's `None` *can
arise only from* the by-default arm. **The biconditional form that has been
circulating — that the `None` holds "iff `by_default_controller()` is `None`" — is
false and is deliberately not written here**, because where the object row answers,
the by-default arm is not taken and that accessor is never called at all.

**(C2) Phase 3's `delegated` re-check gains limb (i)'s second conjunct.** Limb (i)
has **two**: no rung reads the governed field directly, **and** every rung that
contributes a governed-field value does so through the **one named** inner authority.
Phase 3's leg asserted "both of **its** limbs still hold" and then instantiated only
the first — "that no direct governed-field read has appeared in the delegating
authority's body (limb (i))". A body that **substitutes its delegate** while keeping
its declaration passes that re-check (no direct read) and passes limb (ii)'s (the
declared authority is still a needle-holding reader-key member). This is
load-bearing, which is why it is repaired rather than noted: the mis-naming bound
stated at term 6 is bounded **to the record** *on the premise that the body is
fixed*, and a declaration correct at phase 1 whose body's delegate later changes
converts a record error into an **un-rechecked limb-(i) error**, which is not a
record cost. The leg now owes **both** conjuncts — that no governed-field value
arrives in that body other than through the authority its declaration names — which
is limb (i)'s actual content rather than the narrower "no direct read" paraphrase.

**(C3) The indexing's test gains the anchor its subject class needs.** The
obligation's test, read with its reference fixed, is that the destination is `None`
exactly where no controller is known for a subject **in the authority's own class** —
and nothing said what **fixes** an authority's subject class independently of its own
`None` behaviour. For **`delegated`** limb (i)'s named rungs anchor it; for
**terminal**, **keyed** and **`local`** nothing did, so an executor adjudicating a
future term-6 site could define the subject class as exactly the class on which the
authority returns non-`None`, and **the obligation would self-certify** — the failure
case this file already supplies ("`None` can arise while a controller **is** known")
could then never be exhibited. The repair is one sentence: the subject class is fixed
by the authority's **rungs as measured**, never by its asserted answer.

**(S-1) The indexing's best support, which round 11 left unmade.**
`targeting_source_controller` is itself a **union-`None`, wider-subject** site whose
meaning sentence uses the **bare** form, and its term-6 status has been **settled in
this file since round 7** — verified round by round rather than asserted. **The
holding is settled, not byte-identical:** round 11's own durable-form repair reshaped
the sentence carrying it without touching the adjudication, which is why this section
says "settled" where a looser claim of byte-identity would have been false. So this
file's **earliest** settled term-6 adjudication **already applies the indexed
reading**: that destination's `None` is produced only when no overlay source, no
stack entry and no object row answers, and the adjudication nonetheless reads that
the `None` "already mean[s] 'no controller for this source'". That is the evidentiary
form of "widens nothing" — the indexing names a reading **already in force at a
settled site** rather than arguing it from the reference's indeterminacy alone.

**(S-2) What makes the mis-naming bound hold, which round 11 also left unmade.**
Because phase 3's term-6 leg is owed for **every site the census classifies term 6**
and not for a declaration-selected subset, the authority a body **actually** delegates
to is swept by that leg **independently of what any declaration names** — it is a
census-classified term-6 site in its own right — and limb (i)'s re-check, in C2's
repaired form, asks of the **body** rather than of the declaration. **So a mis-naming
cannot produce a false green, only a misrouted row.** Stating that connection is what
fully discharges the **mis-naming bound** — an argumentative burden, not a closure
obligation, so this use does not collide with round 10's satisfied/discharged binary.
It is paired with C2 deliberately, since the honest-bound option is sufficient only
given C2.

**Nothing else is revised.** The partition is **four phases**, linearly ordered, and
is untouched; no phase's goal, scope rule, scope-path hints, out-of-bounds list,
claim set, verification row or deferral list changes beyond C2's clause, and **no
deferral attribution moves**. No phase has been accepted — phase 1 is pre-checkpoint
with an uncommitted candidate — so no fix phase is created and none is needed. The
vocabulary is still **six terms** with **no seventh question**; term 6 is still term 6
and every existing reference to it resolves unchanged; the closure obligation still
has exactly **three** shapes and each is **byte-identical**, as are terms 1–5, term
5's `5-K`/`5-P` axis and roster, the no-totaling prohibition, and claim 6(a)'s three
keys — no key's reach is widened. The disposition declaration set is still **closed
at four**. **Two pieces the reviews identified as doing real work remain preserved
verbatim**: limb (ii)'s "**holds in one of the three shapes**", which is what blocks
transitive discharge, and claim 6(e)'s residual's dependency sentence. The
**by-default/unknown distinction is still carried entirely by that residual**, with
its **fail-open** direction and its attribution to **3c** untouched; neither C1 nor
S-1 nor S-2 absorbs it. Term 6's **escalation trigger** text is byte-identical, both
conjuncts included, and so is its knowingly over-broad reach disclosed in the
companion paragraph above. **Charter round 12 adds no CR number to this file in any
role**, verified by diffing the sorted-unique `CR \d{3}(\.\d+[a-z]?)?` token sets of
rounds 11 and 12: the delta is empty, as round 11's against round 10 was, and the set
is the same size it was. Both standing refusals stand: **CR 613.1** is not authority
for any absence decision in this charter, and **CR 109.4** is carried as a concept
and as preserved existing in-code annotations only — C1 refers to such an annotation
in exactly that register, as a record of a known limitation, never as narrowing
authority. Verified narrowing authority is unchanged. **No new text in this round
carries a line number or a site cardinality**, checked with positive controls on both
greps so a zero is a genuine negative rather than a dead instrument. Scope entries
remain literal paths or directories with no globs. No plan deliverable is named
anywhere in this file; the phase-1 plan and its measurements annex are different
artifacts and charter round 12 does not edit them. The H1's "(round 8)" provenance
label is carried **byte-identical**, as rounds 9, 10 and 11 also carried it — a
known, recorded, deliberately-unspent residual. The carried `targeting_source_controller`
coordinate and the `.then_some(entry.controller)` expression in phase 3's leg are
**exact at this base** and are carried byte-identical; the live worktree's
`.and_then(|entry| entry.by_default_controller())` is the executor's uncommitted
candidate, not drift in this file, and this round re-verified both against the base
object rather than inheriting the claim.

**Every prior round's record section below is history and is carried byte-identical,
including where a later round changed what it describes.** That standing convention
bears here too, and names the right text: it was round 11's **body**, not its record
section, that carried R2's rationale in the arity-keyed form C1 has now re-keyed and
limb (i)'s re-check in the single-conjunct form C2 has now repaired — round 11's
record section below describes R2 only at the level of **what a `delegated` tag's
meaning sentence must name**, and does not describe that re-check. A reader must read
a round's record as a record of that round and the body as the obligation in force.

---

## What round 11 changed — one narrow decision revision, taken by the user, plus four review repairs

**Input:** `phase-charter-round-10` (2473 lines / 172767 B, md5
`733c11df9ea2f5585caf9d7b344dd892` — all three figures verified against disk before
reading), revised by assertion-guarded replacement so every line round 11 does not
name below is byte-identical. Also read for this round: `phase-fit` Entries 43–50,
the charter-mode review of round 10 (one blocking finding, three moderate, one spot),
`phase-1-plan-round-11` (md5 `ad7adf26408db3566ba4a6d5da815cad`) and
`phase-1-measurements-round-11` (md5 `df1d6d887543954ea8984c1893fb2dab`) as
**read-only** context, and the live worktree at `85a8d7ee5` — every measurement this
round relies on was re-derived there, read-only, while an implementation executor
held it. **No source file was edited** to produce this round, no build of any kind
was run, and no git command that mutates anything was issued.

**Round 11 implements exactly one decision, and the user took it.** Round 10's own
measurement fired term 6's escalation trigger: round 10 asserted, in its own voice,
that a delegating authority's `None` is **coarser** than an absent by-default
controller, and invoked no kind warrant — supplying both of the trigger's conjuncts
itself. Round 10 then **routed** a dissenting reader to the trigger rather than
resolving the status, which left that status **open** where this file's other term-6
adjudications resolve it explicitly. Presented with three options, the
user chose **"Index to the authority's own subject class."** So: term 6's reference
phrase **"an absent controller" indexes to the authority's own subject class**, and at
an authority whose subject class is wider than the governed field's, "no controller is
known for this object" **is** the same meaning as an absent controller *for that
authority*. The **meaning obligation therefore HOLDS** at a delegating site and the
**escalation trigger does not fire** there. **This round implements that decision and
does not reopen it.**

**The indexing is expressed as a REACH STATEMENT, not an amendment**, on this file's
own precedent — claim 8's preamble (i) ("This sentence states the reach claim 6(a)
already has: it **widens no key and amends no claim**"). It builds on round 10's limb
(i), which already names the subject-class widening ("Such a rung is what widens the
authority's **subject class**, and the subject-class widening is carried by the
residual, not by this limb"), rather than restating it. It **adds no obligation,
amends no claim, widens no key, and admits no new disposition**: it fixes a reference
term 6's own words already carried but left indeterminate, so the delegating site's
status moves from *open* to *resolved* rather than from refused to admitted. The
trigger's second conjunct — that no kind warrant licenses term 5 — and its
**knowingly over-broad reach** (disclosed in the companion paragraph above) are
byte-identical and untouched.

**The by-default/unknown distinction continues to be carried entirely by the
residual to 3c.** Nothing about that residual's content, direction (**fail-open**) or
attribution (**3c**) changes, and round 11 says so at the residual itself so a reader
cannot conclude the indexing absorbed it. The indexing settles what a delegating
authority's `None` *means for that authority*; whether a consumer seat-correct for
"unknown object" is seat-correct for "controllerless object" is a different question
and remains 3c's.

**The five loci round 11 edits, named here rather than left to a diff.** **(R1)** term
6's **meaning obligation** bullet gains the indexing, as a reach statement with its
non-widening scope stated. **(R2)** the **`delegated`** bullet gains the resolution —
the meaning obligation holds, the trigger does not fire, the residual is not absorbed
— in the same form term 6's other adjudications use, together with **what a
`delegated` tag's meaning sentence must name**, so the executor's re-tag is determined
by this charter and not by its own reading. **(R3)** the **tag-declaration** bullet
records what its red list does **not** check — the declaration's **correspondence** to
the body — and what carries that instead. **(R4)** claim 6(e)'s **delegating-wrapper
residual** carries R2's resolution in place of round 10's routing, and its "joins an
existing hand-off" phrase is corrected to name the **precondition** it actually joins.
**(R5)** phase 3's **term-6 leg** opening drops its definite-singular cardinality for
the durable form and scopes its trigger clause by symbol name. One further
single-word repair, **(R6)**, is listed under the review repairs below.

**The four review repairs.** **(M-1)** phase 3's term-6 leg **opened** in the
definite singular — a term-6 site, the `triggers.rs` one, and "the trigger does not
fire" unscoped — contradicting, four lines below, the plural "for every site the
census classifies term 6" that round 9 wrote and round 10 carried, and round 10's own
"**This leg asserts no count, here or anywhere**"; and falsified by round 10's own
adjudication of a further term-6 site, the `delegated` one. The repair is the **durable
form**, not a corrected number: "every site phase 1's adjudication leaves carrying
term 6, as the census reports them", with the trigger clause scoped to
`targeting_source_controller` **by name**. A corrected count would re-arm the identical
defect at the next adjudication; this file's standing rule is that the symbol names
are the coordinates. The carried coordinate and the `.then_some(entry.controller)`
expression in that sentence are **exact at this base** and are carried byte-identical
— the live
worktree's `.and_then(|entry| entry.by_default_controller())` is the executor's
uncommitted candidate, not drift in this file. **(M-2, = R6)** round 10 made
`satisfied` vs `discharged` a sharp load-bearing binary — shapes *satisfy*, `delegated`
*discharges* — and raised `discharg*` from ten ordinary-English uses to forty-one
without sweeping the prior ones. One prior use collides in the **inverted** sense, in a
sentence this file itself flags as reader-critical: claim 8's preamble (i) read
"term 6's `local` shape is where that obligation is **discharged**". **That one word
becomes `satisfied`**, which is the word round 10's own binary assigns to a shape. The
other round-9 uses (term 5's assert record, the writer key, the ledger, and limb
(ii)'s per-use-line record) concern **different** obligations and do not collide; they
are untouched. **(M-3, = R3)** the tag grammar's red list is three membership tests on
the **declared** name and checks no **correspondence** to the body, so a declaration
naming a needle-holding authority the body does not actually delegate to passes it.
Round 11 states what carries that instead, with the honest bound: it is limb (i)'s own
requirement, established by measurement in phase 1; and after phase 2 privacy
guarantees the discharge's **substance** but not the declaration's accuracy, so a
mis-naming's cost is **bounded to the record**. **(S-1, inside R4)** the residual's
"joins an existing hand-off rather than minting a new one" overstated: §5 is
byte-identical and enumerates **two handovers** — the `cargo ai-gate` premise and the
term-5 `5-P` roster — and this residual is neither. What it joins is the
**precondition**, and the phrase now says so. **This is not an attribution change**:
claim 6(e) is this charter's attributed-residual surface, its peer residuals are
likewise attributed only there, and the attribution does not move.

**Nothing else is revised.** The partition is **four phases**, linearly ordered, and is
untouched; no phase's goal, scope rule, scope-path hints, out-of-bounds list, claim
set, verification row or deferral list changes, and **no deferral attribution moves**.
No phase has been accepted — phase 1 is pre-checkpoint with an uncommitted candidate —
so no fix phase is created and none is needed. The vocabulary is still **six terms**
with **no seventh question**; term 6 is still term 6 and every existing reference to it
resolves unchanged; the closure obligation still has exactly **three** shapes and each
is **byte-identical**, as are terms 1–5, term 5's `5-K`/`5-P` axis and roster, the
no-totaling prohibition, and claim 6(a)'s three keys — no key's reach is widened.
**Round 11 adds no CR number to this file in any role**, verified by diffing the
sorted-unique `CR \d{3}(\.\d+[a-z]?)?` token sets of rounds 10 and 11: the delta is
empty, as round 10's against round 9 was. Both standing refusals stand: **CR 613.1**
is not authority for any absence decision in this charter, and **CR 109.4** is carried
as a concept and as preserved existing in-code annotations only, never as narrowing
authority. **Two pieces the review identified as doing real work are preserved
verbatim**: limb (ii)'s "**holds in one of the three shapes**", which is what blocks
transitive discharge (a `delegated` authority's closure is discharged rather than
satisfied, so discharges cannot chain), and the residual's dependency sentence ("This
residual exists only because the clause above is now closed … a later reader must not
mistake it for the contradiction it replaces …"). **No new text in this round carries
a line number or a site cardinality.** Scope entries remain literal paths or
directories with no globs. No plan deliverable is named anywhere in this file; the
phase-1 plan and its measurements annex are different artifacts and round 11 does not
edit them. The H1's "(round 8)" provenance label is carried **byte-identical**, as
rounds 9 and 10 also carried it — a known, recorded, deliberately-unspent residual.

**Every prior round's record section below is history and is carried byte-identical,
including where a later round changed what it describes.** This is this file's standing
convention — round 7's record still describes a leg rounds 8 and 10 then changed — and
it matters twice here. Round 10's record states that "the **meaning obligation**'s
status at a delegating site is not re-adjudicated here" and that it "routes a reader
who concludes the coarsening defeats the meaning obligation to term 6's **existing**
escalation trigger". Both were true **of round 10**. Round 11 takes exactly the
judgement round 10 recorded as deliberately not taken, and the routing round 10
describes no longer exists in the body. A reader must read a round's record as a record
of that round and the body as the obligation in force.

---

## What round 10 changed — one decision revision, taken by the user, implemented and not reopened

**Input:** `phase-charter-round-9` (2169 lines / 149101 B, md5
`51272ed126c1170d350318f211853c48` — all three figures verified against disk before
reading), revised by assertion-guarded replacement so every line round 10 does not
name below is byte-identical. Also read for this round: `phase-fit` Entries 43–48
(the escalation and the user's decision), `phase-1-plan-round-11` and
`phase-1-measurements-round-11` as **read-only** context, and the live worktree at
`85a8d7ee5` — every measurement this round relies on was re-derived there, read-only,
while an implementation executor held it. No source file was edited to produce this
round and no build was run.

**Round 10 implements exactly one decision, and the user took it.** On the
round-6/round-8 decision-revision precedent, it answers the gap the phase-1
executor's tagging exposed: a term-6 wrapper whose governed-field value arrives
**solely** from an already-keyed authority had **no admissible closure shape** —
`terminal` fails because the value is read back into seat decisions, `local` is
structurally unavailable at a function return, and `keyed` **does not hold** rather
than merely holding unenforced, since that shape requires the destination's own name
to *join* claim 6(a)'s reader key and the wrapper's name is not in it. Presented with
four enumerated dispositions, the user chose **"Narrow: delegation discharges it"** —
such a wrapper's closure obligation is **discharged by that inner authority** — and
**explicitly accepted the burden** that the outer wrapper's consumers remain
non-members, so that exposure becomes a **separately attributable residual**,
legitimate *because* the clause's closure is satisfied at the inner keyed site,
rather than the contradiction it was. The fourth-shape option was declined, the
single-site class test and CLAUDE.md's categorical-boundary rule being among the
stated reasons. **This round implements that decision and does not reopen it.**

**Nothing else is revised.** The partition is **four phases**, linearly ordered, and
is untouched; no phase's goal, scope rule, scope-path hints, out-of-bounds list,
claim set, verification plan rows or deferral list changes, and **no deferral
attribution moves**. No phase has been accepted — phase 1 is pre-checkpoint with an
uncommitted candidate — so no fix phase is created and none is needed. The
vocabulary is still **six terms** with **no seventh question**; term 6 is still term
6 and every existing reference to it resolves unchanged; the closure obligation still
has exactly **three** shapes and each is byte-identical; term 5, its `5-K`/`5-P` axis
and the no-totaling prohibition are byte-identical; claim 6(a)'s three keys are
unamended and no key's reach is widened. **Round 10 adds no CR number to this file in
any role** — the narrowing is a census-mechanics decision and rests on authority this
file already carries — and both standing refusals stand: **CR 613.1** is not
authority for any absence decision in this charter, and **CR 109.4** is carried as a
concept and as preserved existing in-code annotations only, never as narrowing
authority. No plan deliverable is named anywhere in this file; the phase-1 plan and
its measurements annex are different artifacts and round 10 does not edit them. The
H1's "(round 8)" provenance label is carried **byte-identical**, as round 9 also
carried it; it is a stale label rather than a claim, and correcting it is not this
decision's.

**The five loci round 10 edits, named here rather than left to a diff.**
**(R1)** term 6's **closure-obligation lead-in** gains the precondition clause: the
obligation is live *unless discharged*, and where live it is still satisfied in one
of three shapes. **(R2)** a new term-6 sub-bullet, **the `delegated` discharge**,
which states the precondition, its two limbs, what a delegating site's tag declares,
the class it covers, and this run's adjudication of it. **(R3)** claim 6(e)'s
**Wrapper and macro mediation** clause: its closing "Direction: closed by that
obligation" is made **true** rather than contradicted, and it hands off to the new
residual for what the discharge does not close. **(R4)** claim 6(e) gains a **new
residual bullet** for a delegating wrapper's consumers — direction **fail-open**,
attributed to **3c**, with the dependency on R3's closure made explicit. **(R5)**
phase 3's **term-6 leg** names the discharge and its both-limbs re-check, so a site
carrying the new disposition cannot pass a leg that never mentions it — the exact
failure round 9 repaired for `local`. **That leg still asserts no count, and round 10
adds none anywhere.**

**Why this is a parameterization and not a seventh term — stated here because round 8
set the precedent and a reader should be able to check round 10 against it.** Round 8
added `local` as "a parameterization of the closure obligation, not a seventh term and
not a renumbering" by giving an **axis** to the one structural question the obligation
asks. Round 10 does strictly less: it adds **no point on that axis**. It states a
**precondition on whether the obligation is live at all** — the question that
logically precedes choosing a shape — and leaves the axis and its three points
exactly where round 8 left them. Nothing is renumbered and no term-6 reference, in
this file or in any plan round, is invalidated.

**The one adjacent judgement round 10 deliberately does not take**, recorded so a
later reader does not read silence as a ruling: the **meaning obligation**'s status at
a delegating site is not re-adjudicated here. That is the landed tag's adjudication
and phase 3's leg's to re-check. Round 10 only *names* the coarsening that makes it
interesting — see claim 6(e)'s new residual bullet — and routes a reader who concludes
the coarsening defeats the meaning obligation to term 6's **existing** escalation
trigger, which is a further decision revision and not a plan choice. That routing is
fail-closed and changes no obligation.

---

## What round 9 changed — a sentence-level repair round, no decision re-taken

**Round 9 takes no design decision.** It repairs five findings from the charter-mode
review of `phase-charter-round-8` (which returned **zero blocking findings**) and
nothing else. `local`, its two limbs, the three absence behaviours, the fail-closed
guard, and the licensing of the widened-local shape over the drop-projection all
stand exactly as round 8 settled them. No term is renumbered, no seventh term or
seventh key is added, claim 6(a) is unamended, no key's reach is widened, term 5 is
byte-identical, and no phase's goal, scope-path hints, out-of-bounds list, claim
set, verification plan rows or deferral list changes. **Phase 1's out-of-bounds list
is deliberately *not* edited** — scoping "declared type" there would have been a cap
breach; the repair lands in term 6's bullet instead. No plan deliverable is named
anywhere in this file. The phase-1 plan and its measurements annex are a different
artifact and round 9 does not edit them.

The five repairs, each a sentence or a clause: **(M1)** term 6's `local` bullet —
the no-totaling prohibition is restated so the spelling list is illustrative and the
closed three-behaviour enumeration is operative, the read-side term-5 carve-out is
dropped at an enumerated write, and plain `unwrap` is named in both surviving
spelling lists. **(S1)** round 8's "Not touched" list is reformulated so it no
longer contradicts its own changed-list. **(S2)** `CR 613.1` gains a one-line
refusal entry in the CR inventory, on the shape `CR 109.4` already establishes
there. **(S3)** the `local` adjudication drops a numeral it disclaims asserting two
sentences later, keeping the structural identification. **(S5)** the licensing
bullet gains a clause on a local's type **ascription**.

**Two loci round 8 listed as untouched are edited by round 9**, named here rather
than left to a diff: the **no-totaling prohibition** (M1, at both its write-side and
read-side spellings) and this file's **CR inventory** (S2). Neither widens an
obligation beyond what the consuming plan's census instrument already enforces —
M1's added spelling is already in that instrument's prohibition list, and S2's entry
records a refusal rather than conferring authority. Five further loci the review
routes to the **plan** round are not round 9's and are untouched here.

---

## What round 8 changed, in one place, so the next reviewer can diff intent rather than prose

**Round 8 is a decision revision of exactly one decision**, authorized by the
user after a phase-1 executor halted on two in-scope reads the vocabulary could
not classify and a phase-1 planner adjudicated the gap real rather than
resolvable in a plan round. It revises `phase-charter-round-7` (1878 lines /
127828 B, md5 `4082d6137ef84bc63ce259162a201788` — all three figures verified
against disk before reading) by assertion-guarded replacement, so every line
round 8 does not name below is byte-identical. No source file was edited to
produce it, and no build was run.

**The one decision: term 6's closure obligation gains a third per-site shape,
`local`.** It is a **parameterization**, on the precedent of term 5's `5-K`/`5-P`
axis and for the same reason — a leaf-level parameterization of one existing
structural axis keeps every reference resolving, where a renumbering would
invalidate six rounds of plan convergence. **No term is renumbered, no seventh
term is added, and terms 1 through 5 are untouched** except where a
cross-reference must now name the new shape.

- **Term 6's closure obligation** moves from two shapes to three. `terminal` and
  `keyed` are byte-identical; `local` is new and carries its own bullet: the
  shape, why it is available in phase 1 at all, its two closure limbs, how limb
  (ii) resolves the admitting-key problem **without naming a key and without
  widening one**, the three admissible absence behaviours with `total` forbidden,
  which code shape it licenses and which it refuses, and the adjudication of the
  instance that forced it.
- **Claim 8's preamble (i)** gains a scope sentence stating the reach claim 6(a)'s
  writer key already has — a write **of the by-default controller field** and
  nothing else. This is the premise term 6's `local` shape turns on, and a reader
  who assumes the preamble's "governed instead by" reaches further re-derives the
  gap. **It widens no key and amends no claim.**
- **Claim 6(e)'s Aliasing clause** gains the sentence its Wrapper neighbour
  already carried: an `Option`-shaped binding one of whose uses asks no question
  is a term-6 site governed by term 6's closure obligation. That asymmetry was
  the gap.
- **Phase 3's term-6 verification leg** now enumerates three closure shapes
  instead of two, so a `local` site cannot pass a leg that never names it.

**Not touched — stated as the cap audit instrument, so it must not contradict the
changed-list above it.** Round 8's four edited loci are the four bullets above,
three of which land inside Phase 1's claims section and one inside Phase 3's
verification plan; those sections are therefore *edited*, and the invariant the
cap asserts is about their **content**, not their untouchedness. Precisely: **no
claim is added to or removed from any phase's claim set, no claim's obligations
are widened, and no verification row is added or removed.** Beyond that: no
phase's goal, scope-path hints, out-of-bounds list or deferral list changes; the
partition and every figure in §6's phase-fit table stand; terms 1–5 are
byte-identical, including term 5's `5-K`/`5-P` axis and its `5-P` adjudication
and roster; term 6's head, meaning obligation, `terminal` and `keyed` shapes, its
existing adjudication paragraph and its knowingly over-broad escalation trigger
are byte-identical; §5's seam notes and §7's attribution are untouched; and
round 8 adds no CR number to this file's CR inventory. The phase-1 plan and its
measurements annex are a different artifact and round 8 does not edit them.

---

## What round 7 changed, in one place, so the next reviewer can diff intent rather than prose

Round 7 is a **copy-edit round with no new design**: it discharges round 6's
review findings and corrects this file's self-description. No phase is re-sized,
no claim renumbered, no term renamed or redefined, no figure refreshed and no
verdict moved. Everything round 6 froze stands.

- **M-2 — phase 3's term-6 verification leg** no longer asserts that no site
  carries term 6, and no longer asks for a census reporting zero of them.
  Phase 1's adjudication leaves a term-6 site whose *meaning* obligation holds,
  so the decision-revision trigger does not fire and the site's term is **not**
  re-adjudicated here; the leg becomes term 6's closure obligation plus a
  classification-set stability check.
- **M-3 — the companion paragraph** above now names both current rationale
  files, and term 6's knowingly over-broad escalation trigger — previously
  disclosed only in a rationale this file never referenced — is disclosed here,
  where a planner following this file's own pointer meets it.
- **Self-description, corrected because this file is about to be dispatched
  against.** The H1 named round 6. The CR-numbers section below presented itself
  as this charter's CR inventory while omitting CR 608.2, CR 800.4g and
  CR 800.4h, which this file carries in term 5's `5-P` adjudication.
- **Three rationale-only corrections**, in `phase-charter-round-7-rationale`:
  both surviving unparameterized "kind warrant" gates are recorded rather than
  one; the "no new CR citation" claim is qualified; and the 5-P roster's
  tripwire is described where it actually fires.

---

## What round 6 changed, in one place, so the next reviewer can diff intent rather than prose

Round 6 is **one decision and three factual corrections.** Nothing else is
touched, no phase is re-sized, no claim is renumbered, and no term is renamed.

- **The decision — term 5 gains a second warrant kind, `5-P` (phase-ordering).**
  Phase 1's executor measured a term-5 site at which no *kind* warrant exists and
  no fallback is permitted, so the vocabulary's closure had nothing to offer and
  the site could not be classified. The three routes out were: extend phase 1 into
  phase 4's `WaitingFor` region; weaken claim 1's completeness proof to admit a
  named survivor; or say honestly what warrants the assertion. The charter takes
  the third. `5-P` is **not** a kind warrant and is not disguised as one: it is
  assert-present warranted by *this run's phase order*, it carries a precondition
  that is a property of the sequencing rather than of the type system, and it
  carries a re-adjudication obligation on **3c** and an in-code tripwire. Term 5's
  definition states it; claim 9, the closure paragraph and phase 3's term-5
  verification leg are brought into agreement with it; and the one site that
  forced it is adjudicated there by name, in the same idiom term 6's
  propagated-caster decision already uses.
- **Correction 1 — the live-controller authority set is four-way, not three-way**
  (claim 2). The fourth is `game/stack.rs`'s `resolving_object_controller`, whose
  fallback arm is `.unwrap_or(entry.controller)`, the same shape as the other
  three. **No round of this charter names it** (verified: zero occurrences of the
  symbol in `phase-charter-FROZEN`), the phase-1 plan's authority measurement
  returned three, and the compiler found it only when phase 1's executor widened
  the return type — which is the whole reason claim 2 is a compiler enumeration.
  It is also the authority whose only unwarranted production caller forced the
  `5-P` decision. This is a factual correction
  to a set the charter told the plan to enumerate by compiler; it re-opens nothing
  and changes no phase's verdict — both of its consuming files are already inside
  phase 1's scope rule, which is a subsystem rule rather than a file inventory.
- **Correction 2 — the base moved and every coordinate with it** (recorded in
  "Run base" above and in the round-6 base-movement record below). The design
  premise was re-measured at the new base and holds; the *scope* is materially
  larger.
- **Correction 3 — phase 3's term-3 destination set and T2 figure moved**
  (the round-6 base-movement record). Recorded, not re-partitioned.

### Round-6 base-movement record — measured at `85a8d7ee5`, recorded so no later phase re-opens it

Carried from the run's own process record and from the phase-1 executor's
compiler enumeration at this base. **None of it changes any phase-fit verdict**,
and none of it is a re-partition: T1 = 1 is what refuses the conjunction for
phase 1 and it is insensitive to T2 at any value above the threshold, and phase 3
at its corrected T2 still fails the conjunction.

- **The design premise is intact.** `StackEntry` is still the bare four-field
  struct deriving exactly `Debug, Clone, PartialEq, Eq, Serialize, Deserialize`
  — no `Hash`, no `Copy`, no `Default`. Claim 7's instrument and the serde
  decision rest on that absence and it holds.
- **Phase 1's materialized scope is 45 production paths**, against the 36 the
  plan expected. The materialized `SCOPE_PATHS` is frozen from the compiler
  enumeration at this base, never transcribed from a prior pass's table. Phase 1
  stays single-phase.
- **Phase 3's term-3 destination class is seven, not six**, and its T2 moves
  **8 → 11**. The seventh destination is `crates/phase-llm/src/game_decision.rs`
  (a stack entry's controller folded into a prompt string). It had **zero**
  occurrences in rounds 1–5 of this charter, so — exactly as `game/scenario.rs`
  does — it enters by compiler force and takes the standing-class attribution rather
  than a scope-rule re-argument. It is named in phase 3's scope rule for
  discoverability only.
- **The compiler reached four population members no receiver-keyed grep can
  reach**, in a file absent from every prior round's population. That is direct
  vindication of claim 1's choice of instrument — compiler as instrument, grep as
  cross-check — and it is why no figure in this charter may be inherited.
- **Not re-adjudicated here, and deliberately so:** every per-term count, every
  census cardinality and every site coordinate the phase-1 *plan* carries. Those
  are plan text, amended against the plan, and a later reader must not treat this
  record as having refreshed them.

---

## What round 5 changed, in one place, so the next reviewer can diff intent rather than prose

Round 5 is **two local repairs and nothing else.** Round 4's review left exactly
two findings open and re-audited everything else clean, so nothing else is
touched: the population-census frame, the question-keyed vocabulary and its
term 1a/1b parameterization, claim 6's read/write scoping, the
`replace_controller` net-new-API framing, §7's three parent rows and §6's table
are all carried forward unchanged. **No claim is renumbered.** Phase 2 gains a
**claim 7** at the end of its list; phase 1's claim 1 and phase 3's claim 6 each
gain an obligation; three goals and one scope rule change wording.

- **F1 (decision) closed by giving the in-module construction population an owner
  and an instrument that reaches it.** Phase 2's goal now covers every
  construction site **in and out of** the defining module. Phase 2's new
  **claim 7** names the instrument, since privatization provably is not one: a
  private field stays constructible by struct literal inside its own module and
  that module's descendants, so claim 1's post-privatization error list is empty
  for the declaring file *by construction* — the same blindness claim 6(a)'s
  defining-module key answers on the read side, here on the construction side.
  Phase 1's claim 1 **splits** pass 2's error list and hands the construction half
  over instead of discarding it. §0 A1 stops asserting **zero** construction-site
  edits in phase 3 and states the condition under which it is zero. Phase 3's goal
  names the in-module half and tells its executor that a construction-site type
  error met there is a phase-2 escape to report, never a site to repair by
  spelling `Some(..)`. And the 2→3 seam gains the mirror of the read-side seam A2
  describes: phase 3's green tree, not phase 2's, is the completeness proof for the
  in-module construction sweep.
- **F2 (review-only) applied with its supplied replacement sentence and its
  supplied measurement.** Phase 3's scope rule no longer asserts that the widening
  falsifies the measured-size table row's middle column. Whether that row moves is
  **phase 3's claim 6 to establish**, and claim 6 now carries the before/after
  `-Zprint-type-sizes` pair that establishes it. The charter asserts no figure
  either way.
- **No count moves, and §6 says why per repair.** Phase 1 is still **one unit**.

---

## 0. Why this decomposition, and the green-tree seams it rests on

The whole task is one type change with a very large mechanical shadow. Three
facts determine where a seam can fall; each is stated as a **claim a phase must
establish**, never as a fact about the code.

- **A1 — privatization and widening have different break sets.** Making the field
  private breaks construction sites (literals/patterns outside the defining
  module) and reads outside it. Widening it to `Option<PlayerId>` breaks *every*
  construction site by type, privately or not. So "privatize" and "widen" are
  separable — and the second half of that asymmetry is a **condition, not a
  conclusion**: "widen after the constructor exists" costs zero construction-site
  edits **only if every construction site was routed through the constructor in
  phase 2, including the sites inside the defining module that privacy never
  bound**. Phase 2's goal and its claim 7 carry that condition; where it holds,
  every site hands a `PlayerId` to the constructor and the widening is confined to
  the constructor and accessor bodies; where it does not, the widening reds each
  unrouted literal by type.
- **A2 — reads and constructions are separable in the other direction.** While
  the field is still `pub`, reads can be routed through accessors with the tree
  green and the suite green, and construction sites untouched. Privatizing
  afterwards turns any read the routing pass missed into a compile error — **for
  reads outside the defining module only**. A private field stays readable
  throughout `crate::types::game_state` and its descendants, including that
  file's inline `#[cfg(test)]` modules, so privatization cannot red an in-module
  read. Those rest on phase 1's claim-1 rename instrument *as a one-time
  measurement* and, as a standing detector, on the defining-module key claim
  6(a) adds. With that qualifier, the *next* phase's green tree is the
  completeness proof for the previous phase's sweep **outside the defining
  module**. This is a genuine dependency seam in the T3 sense, and it is the seam
  the draft did not take.
- **A3 — the judgement and the bulk are on opposite sides of that seam.** The
  read rewrites carry every semantic decision in the task (the hazard class and
  its narrowing vocabulary, the classification of each read, the hoists, the
  assert-present narrows, and the AI cache-key fold). The construction rewrites
  carry none: they are `StackEntry { a, b, c, d }` →
  `StackEntry::new(a, b, c, d)`. Keeping them in one diff is what makes the diff
  unreviewable.

Hence the order: **route reads → privatize constructions → widen the shape →
close the admission holes and bump.** Nothing can be reordered: widening before
the constructor exists forces every construction site to spell `Some(..)` (which
the parent charter's scope list explicitly exists to avoid) and then forces a
second sweep of the same sites; privatizing before the reads are routed collapses
phases 1 and 2 back into one diff.

**Candidate split points considered and rejected** → `phase-charter-rationale`
§R0. Eight candidates, each with the reason it fails; the two that fail on a
phase-fit conjunction are marked there.

**No feasibility exit is taken: green-tree seams exist at 1→2, 2→3 and 3→4.** The
one lint hazard that could have closed the 1→2 seam — an always-`Some` accessor
tripping `clippy::unnecessary_wraps` under `-D warnings` — is contingent on a
workspace or crate lint table, and phase 1's plan confirms the absence of one at
its own base before relying on the seam. Phase 1's goal states the always-`Some`
`Option` shape, which is what keeps this contingency real rather than
hypothetical.

### Verification cadence for every phase

Tilt is not running in this checkout and is not to be installed. `cargo fmt
--all` runs directly. Every compiling cargo invocation is wrapped **per
invocation** as `flock /tmp/claude-1000/cargo.lock nice -n 19 cargo …` with
`CARGO_TARGET_DIR=/home/rajah/.cache/cargo-target-onstack-3a`, after claiming the
advisory `cargo-lock` row in `WORKLIST.md` on the fork's main and releasing it
right after; a held row is coordinated with its holder, never raced. Local builds
exclude `feed-scraper` and `phase-server`; **`crates/phase-server` is CI-verified
only** and every phase whose sweep reaches it must say so in its commit message.
`crates/phase-llm` *is* locally buildable and is inside `--workspace` clippy — a
phase that forgets it will red locally, not in CI. A std-only `rustc` probe in
the scratchpad needs neither cargo nor the lock, and is the right instrument for a
question about a `std` trait implementation's behaviour; round 2's review used one
to settle the `Hash for Option<T>` premise and phase 1 may do likewise.

### CR numbers used in this charter (each grep-verified in `docs/MagicCompRules.txt` at this base)

**The existence warrant — why a controllerless on-stack object can only be combat
damage.** CR 112.2 — cite **the by-default-controller sentence** ("A spell's
controller is, by default, the player who put it on the stack"), not the rule's
*first* sentence, which is about the spell's **owner**. The rule's closing
sentence, "Every spell has a controller," is verbatim rule text and carries real
weight here: with CR 113.8 (the controller of an activated ability is the player
who activated it; of a non-delayed triggered ability, the player who controlled or
else owned its source) and CR 603.7d–g (which assign a delayed triggered
ability's controller unconditionally), the conjunction is **total** over spells
and abilities. So the `None` arm phase 3 introduces is reachable only for a stack
object that is neither a spell nor an ability — which is the type-level warrant
for "no controller **iff** the kind is combat damage". This same warrant is what
licenses the vocabulary's assert-present class **in its kind-warranted (5-K) half,
and only there** — term 5's `5-P` half rests on this run's phase ordering, which no
CR rule licenses and which this charter therefore makes 3c re-adjudicate.

**The relation warrant — why absence answers `false` to both "yours" and "an
opponent's".** CR 102.2 (in a two-player game a player's opponent is the other
player) and CR 102.3 (in a team game, opponents are all players not on their
team). Both define `opponent` as a relation **between players**. With no
controller there is no player to stand in the relation, so an opponent-scoped
predicate over a controllerless object is false — and it is false for the same
reason a seat-scoped predicate is, which is why the complement of "yours" is the
wrong answer.
**This, not CR 109.4, is the authority the narrowing decisions are measured
against.**

**CR 109.4 — carried as a concept and as a preserved in-code annotation, never as
narrowing authority.** Its first sentence ("Only objects on the stack or on the
battlefield have a controller") is a *necessary* condition on having a controller
and therefore does not contradict the `None` arm, but equally does not establish
it. Its second sentence scopes explicitly to objects "neither on the stack nor on
the battlefield". And the rule closes "There are six exceptions to this rule:" —
a rule with six enumerated exceptions cannot carry an "iff", which makes the
refusal **required** rather than merely cautious. So CR 109.4 supplies the
*concept* of controllerlessness and is **not** a ruling about an on-stack
controllerless object; citing it as authority for the existence of one, or for
what an on-stack absent controller answers, would over-claim. The run preserves
the existing CR 109.4 annotations it meets verbatim — in `game/stack.rs`'s
snapshot authority and in `game/derived_views.rs`'s announcement-window authority,
both of which use the first sentence legitimately, to reason about *which*
controller a live read returns — and adds no new CR 109.4 annotation on the
narrowing axis.

**CR 613.1 — recorded as a refusal, never as authority** (line 2964; round 8 named
it in term 6's `local` bullet and round 9 enters it here, because this section's
header is "CR numbers **used** in this charter" and a recorded refusal is a use).
It is the characteristic-determination and layer-series rule — the values of an
object's characteristics are determined starting from the actual object, then all
applicable continuous effects are applied in a series of layers — and it says
nothing about controllers. It is therefore **not** authority for any absence
decision in this charter. Its sub-rule **CR 613.1b** (layer 2, control-changing
effects) is a separate entry, cited in *Others* below, and is used only to
*locate* a layer-2 reset; this refusal does not disturb it, nor the codebase's
existing `CR 611.2 + CR 613.1` annotation, which uses the rule for the layer
series and not for absence.

**Others.** CR 601.2a (on proposing a cast, "that player becomes its controller"
— the caster, the historical fact that governs the propagated-caster decision),
CR 405.1 (an ability goes on the stack with no card), CR 405.2 (stack order),
CR 608.2c / CR 608.3 (re-stamping and resolution steps, as the existing
annotations use them), CR 613.1b (layer 2, control-changing effects), CR 800.4a
(a player leaving: "if that player controlled any objects on the stack not
represented by cards, those objects cease to exist" — note the affirmative
"controlled by that player" predicate the sweep must keep), CR 800.4c (keyed on
the by-default controller having left), CR 901.10b (phenomenon abilities remain
on the stack controlled by the new planar controller — the authority for the one
write the run governs), CR 117.3d (passing priority — the authority for the
exclusion-shaped seat predicate's behavioural leg).

**The `5-P` chain's authorities — new to this file in round 6, and already
annotated at the sites.** CR 608.2 (line 2791 — an instant, sorcery or ability's
resolution may involve several steps, with 608.2c–m followed as appropriate),
CR 800.4g (6448 — when an *object* requires a choice from a player who has left
the game, the controller of the object chooses another player to make it) and
CR 800.4h (6450 — when a *rule* requires that choice, the next player in turn
order makes it). These are the authority for the substitute-elector chain that
term 5's `5-P` adjudication reasons about, and all three are already cited **in
code** at the two sites it names: `game/effects/change_zone.rs` annotates
"CR 800.4g + CR 800.4h + CR 608.2m" and `game/effects/choose_from_zone.rs`
annotates "CR 800.4g + CR 800.4h", with "CR 608.2" in its resolution-carrier
`expect`. So round 6 added no rules *authority* — only this file's record of
authority the sites already carried. **CR 608.2m** (2823 — an instant, sorcery or
ability that can legally resolve and then leaves the stack still resolves fully)
enters this file only inside that quoted annotation, and is verified here so the
inventory holds every number the file now names. Line numbers are at this base
(`docs/MagicCompRules.txt`, md5 `89cb0227aa6a4e0b2510e3b4c4e45cb2`); regenerate
any of them with `grep -n '^608\.2[ .]' docs/MagicCompRules.txt`, the form that
distinguishes a rule from its sub-rules, since sub-rules carry no trailing
period.

**Prose only, never as a `CR` annotation:** the pre-M10 rules (2009 CR 600.4a "a
player leaving the game doesn't affect combat damage on the stack", 310.x, 419.x,
502.x). Current CR 310 is Battles; the numbers are reused.

---

## Phase 1 — Route every controller read through a named accessor

### Goal

Make the by-default controller readable only through an intention-named,
**`Option<PlayerId>`-returning** accessor family — always `Some` in this phase,
because the field's type does not change — and widen the live-controller
authorities in lockstep with it, **without** changing the field's type, its
privacy, any serialized shape, any cache-key value, or `PROTOCOL_VERSION`. Every
read site therefore becomes `Option`-shaped here, which is what makes claim 8's
narrowing decisions writable in this phase and what the §0 seam note's
`clippy::unnecessary_wraps` contingency is about.

This phase also lands the run's **single write authority**. **That authority is
net-new API this phase creates; this charter names it `replace_controller`, and
every mention of that name anywhere in this charter is a decision about the
writer's name, never a reference to existing code.** A later phase's planner must
expect to find it only as phase 1's landed output.

This phase carries **all** of the task's semantic judgement and none of its bulk.
It resolves parent-charter **D9 in favour of (b)** — a plain accessor family on
`StackEntry`, with `StackEntryKind::class()` and `StackObjectClass` left untouched
— and relocates D9's enforcement claim from the type into the accessor family's
*names*, its **narrowing vocabulary**, and a fail-closed source census over the
read population plus the defining module and the write authority (claim 6).

### Scope rule (subsystems and anchor paths — the orchestrator materializes `SCOPE_PATHS` at scope-freeze)

- `crates/engine/src/types/game_state.rs` — the reader API and the write
  authority on `impl StackEntry`; every in-module read of the field on a
  `StackEntry` receiver, routed; and the declarations of every type that stores a
  controller propagated out of a `StackEntry` (which includes
  `PendingSpellResolution` and its `cast_controller`; see claim 8's propagated-
  caster decision, which changes no declaration but is adjudicated against one).
- `crates/engine/src/game/stack.rs` — the live-controller accessor, its in-file
  readers, and the resolving-spell snapshot authority that propagates a
  controller into a `cast_controller`-shaped destination.
- `crates/engine/src/game/` — reader call sites (elimination — including the
  `active_spell_resolution` teardown that consumes the propagated caster —
  targeting, filter, triggers, engine **including the CR 117.3d auto-pass
  decision and the announcement-proposer predicate, both exclusion-shaped**,
  `derived_views`' projection body **and its announcement-window live-controller
  authority, whose existing CR 109.4 + CR 601.2a comment block is preserved
  verbatim**, the CR 901.10b planar-handoff write, scenario rendering,
  resolution-choice and copy-shortcut readers, `effects/`).
- `crates/engine/src/ai_support/`, `crates/engine/src/analysis/` — reader call
  sites, including the opponent-scoped stack-object queries that pass a
  controller **into** a relation helper rather than comparing it (vocabulary term
  2) and the exclusion-shaped predicates that sit under a kind warrant
  (term 5).
- `crates/phase-ai/src/`, `crates/manabrew-compat/src/`, `crates/phase-llm/src/`
  — out-of-engine reader call sites, including the policy and search predicates
  that are exclusion-shaped (term 1b). `crates/engine-wasm/src/` and
  `crates/server-core/src/` hold **constructions only**; those are phase 2's.
- `crates/engine/src/source_census.rs`, `crates/engine/tests/integration/`
  (new census module + its `mod` line in `tests/integration/main.rs`).
- **Out of bounds:** anything that changes the field's declared type or privacy;
  any **declared type** of a propagation destination (the propagated-caster
  decision is a narrowing at the write site, not a widening of the destination);
  `StackEntryDisplay`; `client/`; `PROTOCOL_VERSION` and every protocol surface;
  `StackEntryKind::class()` / `StackObjectClass`; the write authority's
  exhaustive kind match (**phase 4**).

### Claims this phase must establish (by measurement, in its own plan)

**1. The complete reader set, production and test.** No inherited count.
Measurement, in **two passes**, because one pass cannot reach both halves
(`docs/proposals/custom-format-engine/PHASE_3A_II_PROBE.md` §2.2 — a failed lib
target means cargo builds neither the lib-test target nor `tests/`, so
`--all-targets` never type-checks the integration binary or the downstream crates
while the lib is red): **pass 1** renames the field and reads the *lib* error
list; the plan routes those reads, restoring a compiling lib; **pass 2** renames
again and runs `--all-targets` over every locally buildable member, which now
reaches `crates/engine/tests/integration/` and the downstream crates. The plan
states that both passes ran, that each asserted `git diff --numstat` was exactly
`1/1` before measuring, and which instrument produced each half. **Pass 2's error
list is split, not filtered.** A rename reds a *construction* as well as a read —
a struct literal naming the field fails `E0560` — and inside the type's declaring
file the rename is the only instrument that reaches a construction at all, because
privacy never binds there and this phase changes no type. The plan therefore
partitions pass 2's errors into **reads**, which this phase routes, and
**constructions**, which it reports and **hands to phase 2's claim 7** rather than
discarding as outside this phase's reader scope. Both halves are reported per
target, because the declaring file's constructions are visible only on the test
target while the lib-only pass is silent on them. A grep is a cross-check, never
the instrument — only the compiler sees a receiver spelled some other way. **This claim is also the authority on the census population**
(claim 6): the census's declared population must be shown to contain every site
this measurement returns, which is the one check that keeps a source-text census
from silently under-reaching. **It additionally reports the type's derive list**
and attributes each derive-mediated read of the field it implies, per claim 6(e).

**2. The complete caller set of the live-controller authorities, and that they are
a lockstep set.** Measurement: compiler enumeration after the return type widens,
not a grep. The set the plan must enumerate is **four-way**, not two and not
three: the by-default accessor, `stack_object_controller`, `derived_views`'
narrower announcement-window authority, and `game/stack.rs`'s
**`resolving_object_controller`** — all four of which share the same fallback
arm, the fourth spelling it `.unwrap_or(entry.controller)` at the tail of its
last-known-controller chain. The fourth was measured by phase 1's executor at
this base after every prior round's census had missed it, which is the standing
reason this claim is a compiler enumeration and not a list: **the cardinality is
the plan's to measure, and the four names above are a floor, not a closed set.**
Any inherited figure (including the brief's corrected count of five callers) is a
prior pass and is not carried.

**3. Which reads are production and which are `#[cfg(test)]`,** taken from pass 2,
which is the only pass that sees the test half. The committed probe doc makes a
claim about this for the hottest file that the draft plan contradicts; the plan
must re-measure rather than inherit either, and record which it is correcting.

**4. That `StackEntryKind::class()`/`StackObjectClass` has a consumer surface
small enough that D9(b) forecloses nothing** — i.e. that folding the controller
into the classification later would remain a small edit. Measurement: exhaustive
grep of both identifiers across `crates/`.

**5. That the census infrastructure admits a fail-closed classification census
over the population claim 6 declares, including its out-of-engine members.**
Measurement: read `crates/engine/src/source_census.rs` (the repo's single
authority on which part of a line is code, and itself the shape this charter is
adopting — its producer guard is a fail-closed population census with an
adjudicated exemption list, and a new file that reads Rust source must either
route through it or be adjudicated with a stated reason, neither silently); read
the census family that already **classifies** occurrences rather than merely
counting them, the members of that family that already walk **multiple crate
roots above the engine manifest** rather than the manifest's `src` alone (since
that capability — not a bare `.join("..")` precedent — is what claim 6(a)'s
cross-crate population requires), and the member of that family that is
**writer-shaped** rather than reader-shaped (which is the precedent for claim
6(a)'s writer key); and register the new module in
`crates/engine/tests/integration/main.rs`. The plan names the modules it read. If
the multi-root capability turns out to be absent at this phase's base, extending
the walk is a plan step and the plan says so; what is **not** acceptable is
copying a single-root pattern and reporting green over a population it cannot
see.

**6. The read population, the defining module, the write authority — and that
every member carries an explicit classification, with no classification meaning
red.** This replaces round 2's form taxonomy as the closure argument; see
`phase-charter-rationale` §R9 for why. The plan must establish:

- **(a) The population's boundary, stated as a rule and not as a list, in three
  keys.** Three keys and not one, because one key cannot reach all three
  surfaces, and a single key claimed to reach them is the over-claim round 3
  made.
  - **Reader key** — every source occupancy of the accessor family's **reader**
    names across the declared roots: the engine's `src`, and the out-of-engine
    reader crates `phase-ai`, `manabrew-compat` and `phase-llm`. The engine-only
    boundary the house single-root pattern yields is **insufficient and silently
    green**, because this hazard's sites straddle crates. Naming the accessor in
    the census key is what makes the population tractable: the bare field token
    is dominated by receivers this run does not touch, so a token-keyed census
    would be swamped while an accessor-keyed one is exact (claim 6's plan
    re-measures the ratio; the rationale records the measurement that rejected
    token keying).
  - **Defining-module field key** — every field-token access on a `StackEntry`
    receiver inside the type's declaring file. This key exists because privacy
    never binds the defining module and the reader key, being keyed on the
    accessor's *names*, is blind by construction to a read that does not call the
    accessor. It is tractable because the key is the field access on that one
    receiver inside that one file, not the bare token and not the crate. **Phase
    1's obligation is that the surviving members of this key are exactly the
    accessor body and the write authority's body**, each an adjudicated survivor
    in the `source_census.rs` EXEMPT shape — file plus a prose reason that has to
    survive a reader who disagrees. Every other in-module read is routed through
    the accessor in this phase.
  - **Writer key** — every source occurrence of the write authority's name. Its
    single admissible classification is the **kind-warranted write**: the write is
    CR 901.10b's planar handoff, and the authority's body must refuse or assert
    against a write for a kind whose existence warrant forbids a controller (the
    exhaustive kind match itself is **phase 4**'s). A second write site, or a
    write that bypasses the authority, reds. This key is read-shaped nowhere: a
    write asks nothing of a controller, so it takes no term from claim 8's
    vocabulary (see claim 8's preamble), and the repo's own writer-shaped census
    is the precedent for governing it this way rather than by inventing a
    seventh question.
  - Test roots are in or out by an explicit decision, on every key (phase 2's
    claim 5 reports both axes), never by omission.
- **(b) In what sense the population is closed, with each instrument's reach
  stated and nothing claimed beyond it.** After phase 2 the field is private, so
  the accessor family is the only read path *outside* the defining module and
  "every read outside the defining module" is "every call site of a named
  function" — compiler-enumerable. Inside the defining module, the standing
  detector is the defining-module field key of (a); claim 1's rename instrument
  reaches the same surface but is a **one-shot measurement performed during this
  phase's plan**, not a landed test, and the plan must not present it as a
  standing detector. **The three instruments are not complementary and their
  conjunction is not claimed to be total**; what is claimed is exactly their
  stated reaches, with the remainder named in (e).
- **(c) That every member carries a classification drawn from the closed
  vocabulary of claim 8 (reader key), or the single admissible classification of
  its key (writer key, defining-module key), and that an unclassified member
  reds.** The frozen content is the *property*, not its spelling: an addition must
  red and a removal must red, which is what lets a newly introduced or re-spelled
  site red without anyone having to recognise its shape. The plan must
  additionally defeat **same-file substitution** — one site added and one removed
  in the same file. The mechanism is the plan's choice and the three mutations are
  the test of it. Note that the two mechanism families meet M3 very differently: a
  **per-site classification predicate** (every population member must carry its
  own classification, checked where it sits) satisfies M3 for the same reason it
  satisfies M1, with no count and no anchor, whereas a **central pinned table**
  keyed by file and count does not and would need a function-scope or equivalent
  anchor on top. The repo's existing counting censuses are the second family;
  `battlefield_entry_authority_census` states in its own prose that its
  function-scope conjunct closes same-file substitution only for the file whose
  hit is anchored to a named function, and declines to generalize the pattern. A
  plan that chooses the second family must therefore show how it meets M3 over a
  population spanning roughly thirty files in four crates without a pin that an
  ordinary refactor reds and a re-pin repairs — the failure mode claim 7 forbids
  for hash digests, for the same reason.
- **(d) The adjudicated exemptions, each with a measured reason** — an exemption
  is an adjudication, not a suppression, and its reason has to survive a reader
  who disagrees.
- **(e) The named residuals, in the repo's own house style — stated rather than
  implied, each with its direction and each either attributed or closed.** The
  repo's censuses carry `RESIDUAL, STATED RATHER THAN IMPLIED` and
  `MEASURED CEILINGS` paragraphs rather than totality claims, and this census
  does the same. The list is frozen content; its measured contents are the plan's.
  - **Derive-mediated reads.** The type's derive list implies reads of the field
    in generated code, inside the defining module, naming no accessor — so no key
    reaches them and privatization leaves them untouched. Claim 1 reports the
    derive list and attributes each implied read it finds: the serialized shape to
    **phase 3's claim 1**, and any whole-entry key fold to **claim 7** and
    **phase 3's claim 1**. **Direction: fail-open for a new one** — a newly
    introduced derive-mediated seat decision (a JSON projection of the field, a
    new whole-entry fold, an entry equality consumed as a seat decision) is
    outside every key and must be attributed by the phase that introduces it.
    This is why claim 7's instrument is specified on the **direct** fold.
  - **Wrapper and macro mediation.** A wrapper function, trait method or
    `macro_rules!` body that names the accessor once while its callers do not. The
    body is a reader-key member; its classification is the question **its callers**
    ask, and if its callers ask more than one question it cannot be classified and
    reds. A wrapper whose return re-exports the `Option` is a term-6 site and is
    governed by term 6's closure obligation — satisfied in one of its three shapes
    where that obligation is live, and **discharged** by term 6's `delegated`
    precondition where the wrapper's governed-field value arrives **solely** from
    another reader-key authority whose own closure holds. **Direction: closed by that
    obligation**, not residual. **Round 10 is the round that makes that sentence true
    rather than contradicted.** Before it, a wholesale-delegating wrapper had no
    admissible shape at all, so this clause marked a direction closed that no
    obligation could actually close, and such a site was left asserting a `keyed`
    claim its instrument does not provide. The discharge is how such a wrapper
    satisfies the obligation, and it satisfies it **at the inner keyed site, which
    genuinely is enforced** — so the direction this clause names is now the one in
    force at every wrapper shape this run meets. **What the discharge does not close
    — a delegating wrapper's own consumers — is a distinct exposure and not this
    clause's; it is stated and attributed as its own residual in the next bullet.**
  - **A delegating wrapper's own consumers — the residual the discharge leaves, and
    the burden the user's decision explicitly accepted.** Where term 6's `delegated`
    precondition discharges the closure obligation, the obligation is satisfied **at
    the inner keyed authority**; it is **not** satisfied at the delegating wrapper's
    own return. That wrapper's consumers are therefore **not** reader-key members, so
    a consumer can total an absent controller into a seat with nothing reding.
    **This residual exists only because the clause above is now closed, and that
    dependency is the whole reason it is recorded here:** a later reader must not
    mistake it for the contradiction it replaces. Before round 10 the exposure was a
    clause asserting a closure nothing provided; after round 10 it is a named,
    bounded, attributed remainder sitting *outside* a closure that holds — which is
    what makes it legitimate rather than concealed. **Direction: fail-open.**
    **Attributed to 3c**, with the reason stated so it survives a reader who
    disagrees: the exposure is reachable only once a production path can put a
    controllerless object on the stack, which is **3c**'s push per the parent
    charter's §9 "Phase 3c". Before 3c a delegated rung cannot yield an absent
    by-default controller, because no such entry exists — the same precondition term
    5's `5-P` half rests on, and which this charter already hands **3c** to
    re-adjudicate (§5). The residual therefore **joins that existing precondition
    rather than minting a new one** — the *precondition*, and not one of §5's **two
    handovers**, which enumerate the `cargo ai-gate` premise and the term-5 `5-P`
    roster and neither of which this residual is — and 3c re-adjudicates it under
    that same obligation. Its attribution is carried **here**, on claim 6(e), which
    is this charter's attributed-residual surface and where this bullet's peer
    residuals are likewise attributed.
    **What specifically is exposed, stated rather than implied, because a residual a
    reader cannot act on is not stated at all:** a delegating authority's `None` is
    **coarser** than an absent by-default controller. It means "no controller is known
    for this object" — a proposition true both of an object nothing answers for and of
    an object that *has* no controller. The seat answer is the same in both cases and
    CR 112.2 makes it the correct one (an entry with no by-default controller is
    necessarily not a spell, so there is no CR 112.2 seat to carry), but the
    coarsening loses the **reason**, and a consumer whose handling is seat-correct for
    "unknown object" is not thereby seat-correct for "controllerless object". That
    distinction is what 3c inherits, and it is the whole content of this residual.
    **Term 6's meaning obligation at a delegating site is adjudicated, and it
    holds** — by the indexing that obligation carries and by the `delegated`
    bullet's resolution of it — **so the escalation trigger does not fire here and
    this coarsening is not a route to one.** That resolution **does not absorb this
    residual**, and the two must not be run together: the indexing settles what a
    delegating authority's `None` means *for that authority*, while what a consumer
    seat-correct for "unknown object" owes a "controllerless object" is the
    different question **this residual carries in its entirety** — unchanged in
    content, **fail-open** in direction, and attributed to **3c**. Phase 3's term-6
    leg re-checks the disposition and both of its limbs; it does not reopen the
    indexing.
  - **Aliasing.** A local binding of the accessor's result. The alias line names
    the accessor, is a reader-key member, and takes the classification of the
    question the eventual use asks. **Where the binding is `Option`-shaped and a
    use of it asks no question — because it writes — there is no question to
    inherit: this clause then supplies no classification, which is not the same as
    supplying the classification "no term", and (c) reds an unclassified member.
    Such a binding is a term-6 site under term 6's `local` shape and is governed
    by term 6's closure obligation** — exactly as the Wrapper clause above routes
    a propagating return, and the sentence round 8 added because its absence was
    the gap: for a wrapper the charter named the propagation case, while for a
    local it marked the direction closed on the tacit premise that the eventual
    use asks a question. **Direction: closed — by the question the use asks where
    there is one, and by term 6's `local` shape where there is not.**
  - **A wrongly classified site.** A site that answers *some* question passes the
    census even if it answers the wrong one. **Direction: fail-open at the census.**
    Phase 3's per-term legs are the second instrument, and their boundary is
    precise and must be stated: the legs are **per term, not per site**, so they
    catch a misclassification only where a leg exercises the misclassified
    expression. This is why claim 8's transformation rule requires each
    transformed site to record its own expression's absence answer and its
    derivation — the record is what makes a misclassification visible to a reader
    at the site, where no leg reaches.

**7. That the AI cache keys' *values* are unchanged.**

- **Where the folds are.** `crates/phase-ai/src/planner/mod.rs` holds the
  planner's controller folds: `quick_state_hash` folds the by-default controller
  **directly**, and `search_position_hash` reaches it only through the whole
  entry's JSON. The plan re-measures which folds exist and how many rather than
  inheriting this description, which is rationale and not a count to rely on.
- **Why this is a defect and not a side effect.** `Hash for Option<T>` writes a
  discriminant before the payload — a premise round 2 settled with a std-only
  `rustc` probe rather than leaving plausible — so routing the direct site through
  an `Option`-returning accessor changes **every transposition key in the
  planner** unless the site hashes the inner `PlayerId`. In the phase whose entire
  claim is behavioural identity, that is a defect.
- **The instrument.** A **differential** assertion in the same build over
  `quick_state_hash`'s direct controller fold: the production hash of a fixture
  board must equal a test-local replica fold that hashes the `PlayerId` payload
  directly, plus the base-vs-after comparison as the process that finds the
  discrepancy. The replica **is** the instrument and carries a comment saying so:
  it is never re-synchronised from production, because a replica repaired by
  re-copying production copies the defect in.
- **Why the second hash needs no replica here.** `search_position_hash` has no
  direct controller read, and this phase changes neither the field's type nor its
  serde spelling — its phase-1 identity is a **corollary** of `quick_state_hash`'s,
  and its shape-driven identity is phase 3's claim 1.
- **What is not acceptable.** A **pinned literal digest**, on either:
  `DefaultHasher`'s output is not stable across toolchains, a pinned literal would
  red on an unrelated toolchain bump, and it would be repaired by re-pinning,
  which destroys the instrument. The relational form is also the house style for
  these hashes — every existing assertion over them compares two in-build
  computations and none pins a digest.
- **What rests on it.** `cargo ai-gate` stays deferred to 3d (parent §6: "run once
  in Phase 3d to confirm no change. No baseline refresh") **only because this
  claim holds**; if it cannot be made to hold, the deferral is a decision
  revision, not a plan choice.

**8. The closed narrowing vocabulary, and each population member's term — decided
in this phase even though most of it is unobservable until phase 3.** The
vocabulary is enumerated by the **question a site asks of a controller**, which
the rules close, rather than by the syntax in which it asks
(`phase-charter-rationale` §R9). The plan must land the terms below, each with the
rule that makes its absent-controller answer correct, and must classify every
**reader-key** member into exactly one.

- **Preamble (i) — the vocabulary classifies reads, and only reads.** A write
  asks nothing of a controller; it sets one. It is therefore not a question, takes
  **no term**, and is governed instead by claim 6(a)'s writer key and by phase 4's
  exhaustive kind match. This is the charter's abstraction-layer rule applied to
  the vocabulary: a term is a question, and a write is not one. Forcing a write
  into the question vocabulary would make the closure mechanism red on correct,
  CR 901.10b-annotated code. **Scope of the "governed instead by", stated in
  round 8 because term 6's `local` shape turns on it and a reader who assumes
  more than it says re-derives a gap.** Claim 6(a)'s writer key is keyed on **the
  write authority's name**, so the governance this preamble names reaches a write
  **of the by-default controller field** and reaches nothing else. A line that
  writes a *different* seat — a different field on a different type — names no
  write authority, is a member of **no** key, and is not CR 901.10b's planar
  handoff; tagging it the kind-warranted write would be a false statement about
  that rule. Such a line is still not a question and still takes **no term**;
  what governs it is the closure obligation of the term carried by the
  propagation that delivered its value, and term 6's `local` shape is where that
  obligation is satisfied. This sentence states the reach claim 6(a) already
  has: it **widens no key and amends no claim**.
- **Preamble (ii) — the transformation rule, which governs polarity.** A term's
  absent-controller answer is the answer the term's **canonical question** takes.
  A site whose expression negates, complements or otherwise transforms that
  question must record the absence answer of **its own expression** and the
  one-line derivation from the term's answer. A site classified under any term
  whose expression value for an absent controller is `true` is a classification
  that must state why. The record is frozen content because it is the only thing
  that makes a misclassification visible at the site (claim 6(e)).

- **(1) Seat predicate, parameterized over polarity.** One question asked at two
  polarities; parameterized rather than split into siblings, because the polarity
  is a leaf-level parameterization of one structural axis and because the shape is
  populous rather than exceptional.
  - **(1a) Affirmative-on-seat** — "is this object controlled by seat *P*?"
    Absence ⇒ **false**. The affirmative comparison is the spelling CR 800.4a's
    sweep must *keep*, since the rule's predicate is "controlled by that player";
    a vocabulary that banned comparisons as such would be unsatisfiable against
    the sweep's own correct code.
  - **(1b) Excluded-from-seat** — "is this object controlled by a seat *other
    than P*?" Absence ⇒ **false**, because there is no other seat to be
    controlled by — and **not** the boolean negation of 1a, whose value for an
    absent controller is `true`. The two are not each other's complements for an
    absent controller, which is structurally the same lesson term 2 teaches about
    itself. The other seat here need not be an opponent: it can be a cost payer, a
    proposal driver or an ability controller, which is why 1b is a seat question
    and not term 2. Where a kind warrant already guards the site, the site is
    **term 5** and not 1b, and the plan states which warrant.
- **(2) Relation predicate** — "is this object controlled by an opponent of *P* /
  a teammate of *P*?" Absence ⇒ **false**, and specifically **not** the
  complement of term 1a. Authority: CR 102.2 / CR 102.3 make `opponent` a
  relation between **players**, so with no controller there is no player to stand
  in it. Two of round 2's spellings are this term asked wrongly — the local bound
  from term 1a and negated on a later line in an opponent context, and the read
  passed **as an argument into a relation helper** that makes the polarity decision
  in the callee. A negated seat read whose context is *not* a relation is term 1b,
  not this term; the distinguishing question is whether the other seat must be an
  opponent. For the helper shape the plan must state the narrowing explicitly: the
  site narrows with an absence-⇒-false combinator (`is_some_and` and its kin) and
  may **not** reach the helper by totaling the `Option` into a seat, because
  `unwrap_or(self_seat)` answers `false` by accident and
  `unwrap_or(any_other_seat)` answers `true`, which is the defect CR 102.2 /
  102.3 forbid.
- **(3) Representation** — the value is carried to a surface that must **show**
  absence and never invent a seat (the display projection, a serialized shape,
  the LLM seat label, the pinned-protocol encode). Most of these land in phase 3;
  the term exists in phase 1 so the sites are classified when they are rewritten.
- **(4) Key fold** — the value is folded into a cache key. Obligations:
  value-stable for a present controller (claim 7) and distinguishing for an absent
  one (phase 3's transposition rows).
- **(5) Assert-present on a named warrant** — the site narrows with a
  rule-citing assertion rather than a fallback, and the plan **names the warrant**
  at every term-5 site, because an unnamed warrant is an unclassified member and
  because a guard that sits *after* the read does not warrant it. This is the term
  §0 A3's assert-present narrows refer to; it is the term that resolves the
  propagated-caster site below; and it is the term for an exclusion-shaped
  predicate whose enclosing scope has already matched a controller-bearing kind.
  The term admits **two warrant kinds, and the plan records which one each site
  takes.** They are parameterized under one term rather than split into siblings
  because they answer the same question and differ only in what licenses the
  answer — the same reason term 1 carries its polarity as 1a/1b. **They are not
  interchangeable and a tag naming neither reds.**
  - **(5-K) Kind warrant** — the site is reachable only for an object whose
    **kind** guarantees a controller, and the plan names the guarding construct
    and the kind set it admits. Authority: CR 112.2 for a spell ("Every spell has
    a controller"), CR 113.8 with CR 603.7d–g for an ability. This is the only
    warrant kind the charter's earlier rounds contemplated, and **every term-5
    site this charter already adjudicates is 5-K**, the propagated-caster sites
    included. A 5-K warrant is a property of the **type system plus the rules**:
    it holds at every base and in every phase, which is why 5-K carries no
    re-adjudication obligation.
  - **(5-P) Phase-ordering warrant — new in round 6, and named for what it
    actually is.** The site's parameter is **not** kind-mediated, so no construct
    can exclude the controllerless kind before the read, and no kind warrant is
    available — but the assertion is nonetheless sound **because of this run's
    own sequencing**, not because of the object's kind. **It is warranted by the
    phase order and by nothing else, and the plan says so in those words.**
    - **Precondition, stated explicitly at every 5-P site.** No production path pushes a
      controllerless object onto the stack until **3c**. **The parent charter
      commits to this in its own words** — its §9 "Phase 3a-II" paragraph states
      that 3a "adds no push authority, so no entry can lack a controller until
      3c", and its §4 matrix assigns "the first pushes of the 3a variant" to 3c —
      so the precondition is a parent-charter commitment and not an accident of
      this run's internal ordering. Within this run it is reinforced by phase 3's
      second constructor having only test callers until that push. **It remains a
      property of a *plan*, not of the type system**: after phase 3 the type
      admits `None` at every one of these sites and only the sequencing keeps one
      from arriving. A 5-P classification whose plan does not state this
      precondition is unclassified.
    - **In-code tripwire — required, not optional.** This run has repeatedly found
      that an obligation recorded only in prose does not survive, so 5-P leaves
      its obligation in the source in two places. **(i)** The assertion's own
      message names the phase-ordering warrant and **3c** — in the message
      string, not in an adjacent comment — so if it ever fires, the panic reports
      its own undischarged obligation to whoever reads the backtrace. **(ii)** The
      census declares a **5-P roster** with its measured cardinality, in the same
      fail-closed shape claim 5 names in the repo's own producer guard — a
      population census with an adjudicated exemption list: a new 5-P site reds on
      arrival under M1, and a roster whose
      cardinality is nonzero is a standing red flag **in the source** rather than
      a sentence in a frozen document. *Not* chosen, deliberately: a
      `debug_assert!` beside the assertion. The hazard here is not a silent wrong
      answer that an assertion would surface — the `expect` already panics
      loudly. The hazard is that the panic is the *wrong behaviour* in 3c, and a
      debug assertion fires at the same moment on the same path while being
      absent from the release build that would meet it first.
    - **Re-adjudication obligation on 3c, which is where the risk lands.**
      **3c** — the phase that first pushes a controllerless object from a
      production path, and therefore the phase that destroys this warrant's
      precondition — **must revisit every site on the 5-P roster before it
      lands**, and for each site do exactly one of three things: **re-warrant** it
      (a 5-K warrant has since become available, or 3c's own routing proves the
      site unreachable for a controllerless object), **widen** it (the parameter
      or the propagation destination becomes `Option`-shaped, which is the route
      phase 1 was forbidden to take), or **refuse** it (the site is a defect and
      3c repairs the caller). Landing 3c with a non-empty, unrevisited roster is a
      defect in 3c, not a deferral. This obligation is recorded again in §5's
      handover so 3c's planner meets it where it looks for inherited questions.
    - **What 5-P does not license.** It is **not** a general exemption from the
      no-totaling prohibition: a fallback is still forbidden at a 5-P site, and
      5-P is available only where a fallback would be and an `Option` widening
      would not. It does **not** apply to any site a controllerless object could
      reach **before** 3c — including by a *test* path, since phase 3 makes such
      objects constructible in tests: if a phase-3 behavioural leg needs to drive
      a controllerless object into a 5-P site, 5-P is refused there and the
      escalation route is a decision revision, not a widened 5-P. And it does not
      reach a site in a common prologue whose own reachability for every kind is
      what makes the assertion wrong rather than merely unwarranted — 5-P names
      *why the object cannot be controllerless yet*, never *why nobody has noticed*.
  - **The adjudication of 5-P in this run, so no executor re-derives it at an
    unclassifiable site.** The one instance this run has measured — the roster's
    cardinality remains the plan's to establish, not this charter's to assert — is
    the substitute-chooser election chain: `game/stack.rs`'s
    `resolving_object_controller` (claim 2's
    fourth authority) is read by `game/players.rs`'s
    `substitute_chooser_election`, whose parameter is a **`&StackEntry`** and
    whose only production callers are
    `game/effects/change_zone.rs`'s arranger election and
    `game/effects/choose_from_zone.rs`'s substitute-chooser election.
    **`change_zone`'s site is 5-K and unchanged**: the call is preceded on its own
    path by `entry.ability().expect(..)`, and `StackEntry::ability()` returns
    `None` for `StackEntryKind::CombatDamage` at an explicit arm, so the kind is
    excluded before the read — a type-mediated warrant, which is available
    wherever the value in hand is a `&ResolvedAbility` and unavailable wherever it
    is a bare `&StackEntry`. **`choose_from_zone`'s site is 5-P**: its entry comes
    straight from the resolution carrier (`state.resolving_stack_entry`, itself
    asserted present under CR 608.2), no construct between that read and the
    election excludes any kind, and the only candidate warrant — "the carrier of
    the ability currently resolving is ability-bearing" — is an invariant about
    **engine state**, not a construct, so it is not nameable as a 5-K guard under
    this term's own words. Widening instead would propagate into a
    `WaitingFor::ChooseFromZoneOpponentChooser` **declaration**, which phase 1's
    own out-of-bounds list defers by name ("any **declared type** of a propagation
    destination", "every protocol surface") — and which **no phase in 3a-II
    claims**: `WaitingFor` appears in no scope rule in this charter, in any round.
    That is not an oversight to repair here. The election's `elector` is a
    `PlayerId` because a choice must be *made by someone*, so widening it is a
    rules question about what a controllerless object's choices do, which **3c**
    owns and which 3a-II cannot answer. Totaling is forbidden by the closure. So
    5-P is the only truthful classification available in phase 1, and the roster
    plus 3c's obligation is where its risk is carried — the honest statement being
    that phase 1 defers a question rather than that it has answered one. Authority for the
    chain's rules content is unchanged (CR 800.4g + CR 800.4h with CR 608.2, as
    the sites' existing annotations already cite). **If a later phase's
    measurement finds a 5-P candidate whose precondition does not hold — a
    production path that can reach it with a controllerless object before 3c —
    that is a decision revision, not a plan choice.**
- **(6) Propagation into a distinct `Option`-shaped destination.** Admissible
  only when **both** obligations hold. The second obligation is new in round 6 and
  is what keeps the vocabulary's closure a property of the value's whole path
  rather than of one line; round 8 parameterized that obligation and changed
  nothing else in this term.
  - **Meaning obligation:** the destination's `None` carries the *same* meaning as
    an absent controller.
    - **What "an absent controller" indexes to — a reach statement, added in round
      11 on the user's decision, stated because a later round's own measurement made
      the reference live and because an unfixed reference phrase routes a reader to
      an escalation instead of to an answer.** The phrase indexes to **the
      authority's own subject class**: the class of things the authority answers
      for. So at an authority whose subject class is **wider** than the governed
      field's, "no controller is known for this object" *is* the same meaning as an
      absent controller **for that authority** — because that is what an absent
      controller means about the things that authority answers for — and the meaning
      obligation **holds** there. The obligation's test, read with its reference
      fixed, is that the destination is `None` exactly where no controller is known
      for a subject in the authority's own class.
    - **What fixes an authority's subject class, stated in charter round 12 because
      the test just above would otherwise be able to self-certify.** An authority's
      subject class is fixed by **its rungs as measured** — the classes of thing the
      arms of its body answer for — and **never by the authority's own asserted
      answer**. In particular it is **not** "the class on which this authority
      returns non-`None`": read that way the obligation's test would be vacuous,
      because every authority is non-`None` exactly where it answers, so every
      destination would pass by construction and the failure case this file names
      just below — a `None` arising while a controller **is** known for a subject in
      the authority's own class — could never be exhibited. For a **`delegated`**
      disposition, limb (i)'s **one named** inner authority together with the rungs
      limb (i) enumerates already supplies that anchor. For **terminal**, **keyed**
      and **`local`** nothing in those shapes' own definitions supplies one, so this
      sentence is what supplies it: the anchor is the same measurement in every case,
      and no disposition reads its subject class off its own `None` behaviour.
    - **The scope of that indexing, stated on the precedent claim 8's preamble (i)
      sets.** **This states the reach term 6's meaning obligation already has: it
      adds no obligation, widens no key and amends no claim.** It fixes a reference
      the obligation's own words carried but left indeterminate, so a site whose
      status this file had already settled is undisturbed and a site whose status it
      had left **open** becomes resolved — not a refused site becoming admitted.
      **The evidence that it widens nothing is a site this file has already settled,
      not an inference from the reference's indeterminacy — stated in charter round
      12 because this is the indexing's strongest support and the round that took the
      decision left it unmade.** This file's **earliest** term-6 adjudication is
      `targeting_source_controller`'s, taken in round 7 and **settled in every round
      since** — its *holding* unchanged throughout, with round 11's durable-form
      repair reshaping the sentence that carries it ("already means" → "already
      meaning", the definite-singular opening dropped) and changing nothing about the
      adjudication. That destination's `None` is produced only when **no overlay
      source, no stack entry and no object row** answers — so it is a `None` whose
      subject class is **wider** than the governed field's, in exactly the way a
      delegating authority's is — and its adjudication reads that the `None`
      "already mean[s] 'no controller for this source'", which is the **indexed**
      reading and not the by-default one. **So the indexing was already in force at
      this file's longest-standing term-6 answer before it was stated.** It names a
      reading a settled site applies rather than deriving a new one, which is the
      evidentiary form of "widens nothing" and is why no settled site moves. The
      obligation is **indexed, not relaxed**: a destination whose `None` can arise
      while a controller **is** known for a subject in the authority's own class
      still fails it, which is the case the escalation trigger exists for. The
      trigger's **second** conjunct — that no kind warrant licenses term 5 — is
      untouched, as is its knowingly over-broad reach disclosed in the companion
      paragraph above.
  - **Closure obligation** — **live at a site unless it is *discharged*** by the
    precondition term 6's `delegated` bullet below states, and where live
    satisfied in one of **three** shapes, chosen per site:
    **terminal** — the destination is serialized or displayed and never read back
    into a seat decision, which collapses the site into term 3; **keyed** — the
    destination's own field name joins claim 6(a)'s reader key, so every consumer
    of the propagated value is itself a population member carrying a term; or
    **`local`** — the shape round 8 added, defined in the bullet below. Without
    this obligation a propagated value leaves the population and its consumers can
    total it into a seat with nothing reding, which is precisely what the
    vocabulary's no-totaling prohibition exists to prevent and which a
    meaning-only test cannot see.
  - **`local` — the third closure shape, added in round 8. A parameterization of
    the closure obligation, not a seventh term and not a renumbering.** Term 6
    stays term 6. What gains an axis is the one structural question the closure
    obligation asks — **what makes the propagated value's consumer set
    enumerable.** `keyed` answers it with a field name that joins the reader key;
    `local` answers it with a lexical bound. That is the same move term 5's
    `5-K`/`5-P` axis makes and for the same reason: a leaf-level parameterization
    of one existing structural axis, so every reference to term 6 keeps resolving
    and no plan round's call sites are invalidated.
    - **The shape.** An `Option`-shaped binding whose scope is **one function
      body**. It is a *distinct* destination in this term's sense — it outlives
      the expression that produced it, is read on later lines, and its `None`s are
      a population the reader key does not see — which is exactly the hazard the
      closure obligation exists to answer.
    - **Why this shape is available in phase 1 at all.** Phase 1's out-of-bounds
      list defers "any **declared type** of a propagation destination". A `let`
      binding inside one function body is not one: nothing outside the body can
      see it, and it crosses no API signature, no serialized shape and no protocol
      surface. **A local's explicit type ascription is likewise not a "declared
      type" in that list's sense** — an ascription on a `let` names no program item
      whose type anything outside the body can observe, so widening one from
      `Vec<(ObjectId, PlayerId)>` to `Vec<(ObjectId, Option<PlayerId>)>` is in
      bounds, and an executor meeting an `E0308` on an ascribed binding has nothing
      to decide. This is stated because the instance that forced the shape carries
      an ascription, so the question is live rather than hypothetical. A local is
      therefore the **only** `Option`-shaped destination this phase may create —
      which is both why the gap surfaced here and why it is closable here rather
      than deferred.
    - **Closed when both limbs hold.**
      - **(i) Enumeration.** The binding's line is the reader-key member claim
        6(e)'s Aliasing clause already makes it, and its classification record
        names the accessor **and enumerates every line that uses the binding**.
        The enumeration must be **exhaustive over the binding's scope** — the
        function body is what makes that tractable and is the whole reason a
        lexical bound can stand in for a field name, since a body closes its uses
        where a field does not. The plan's tag grammar is where the enumeration is
        carried; this charter fixes the requirement, not its spelling.
      - **(ii) Disposition of every enumerated use.** Each enumerated use line is
        **exactly one** of two things, and a use line that is neither is an
        unclassified member and **reds** under claim 6(c):
        - a **reader-key population member carrying a term** — the ordinary case,
          already governed; or
        - a **write**, which takes **no term** by preamble (i), and which the
          record discharges instead by naming the construct that makes the write
          **absence-faithful**, together with what absence does to it.
    - **How limb (ii) resolves the admitting key. This is the substance of the
      shape and it is settled here, not at a call site.** Limb (ii) does **not**
      require an admitting key to be named, and requiring one would reproduce this
      gap one level down. Preamble (i)'s "governed instead by claim 6(a)'s writer
      key" reaches a write **of the by-default controller field** and nothing else
      (preamble (i)'s round-8 scope sentence); a use line that writes a *different*
      seat is a member of no key, so there is no key available to name and naming
      the writer key's single classification would be a false statement about
      CR 901.10b. What limb (ii) requires **in a key's place** is the property a
      key would have bought — that the use cannot total an absent controller into
      a seat. That is the no-totaling prohibition applied at a write rather than at
      a read, and it is discharged by naming the construct and the absence
      behaviour. **The admissible absence behaviours are closed at three:**
      - **drop** — the value carrying the seat is never produced for an absent
        controller, so the write never executes for one;
      - **skip** — the write is guarded on `Some` and does not execute for a
        `None`;
      - **propagate** — the write's own destination is `Option`-shaped and
        receives the `None`.
      **A fourth — `total` — is forbidden,** by the same prohibition that forbids
      it at a read: no `unwrap_or`, no `unwrap_or_default`, no `unwrap_or_else`, no
      `map_or`/`map_or_else` whose map arm is the identity, and no `expect` and no
      plain `unwrap`. **That list is illustrative of the semantics; it is not the
      operative test.** The operative test is the three-behaviour enumeration
      immediately above, and it is closed: an enumerated use whose absence
      behaviour cannot be named from `drop`, `skip` or `propagate` is an
      unclassified member and **reds** under claim 6(c), however it is spelled. The
      spellings are named because they are the ones this codebase reaches for, not
      because the prohibition is a list a fresh spelling could step around.
      **The read-side carve-out for a named term-5 warrant is deliberately dropped
      here, and its absence is a correction rather than an omission:** a write
      takes no term by preamble (i), so no write can hold a `5-K` or `5-P` warrant
      for a carve-out to except, and a term-5-warranted *read* narrows to a present
      value — whereupon the binding is not `Option`-shaped and term 6's head is not
      met at all. The condition therefore has no live instance at a `local` site,
      and a conditional no executor can ever satisfy is worse at an `E0308` than a
      flat prohibition. **So assert-on-absence is not an admissible absence
      behaviour at a `local` site**: panic is not among the closed three, which
      means it reds by the operative test and not merely by a spelling. A `local`
      site whose enumerated write totals — or asserts — is not a
      `local` site; it **reds**. So the shape leaves the vocabulary's closure
      exactly where it was — a propagated value still cannot leave the population
      and be totaled into a seat with nothing reding — and substitutes lexically
      bounded enumeration for a field name joining the reader key, which is the
      only substitution a nameless binding admits.
    - **`local` does not route around claim 6(a).** If an enumerated use *is* a
      write of the by-default controller field, it is a writer-key member and takes
      that key's single admissible classification; limb (ii)'s second half is
      unavailable to it. The shape admits a write **out of** the population; it
      never admits a second write **into** the field this run governs.
    - **The rule that makes the absence answer correct**, which every term in this
      vocabulary must carry. **CR 112.2** — cite the by-default-controller sentence
      and the closing "Every spell has a controller" — is the authority: an entry
      with no by-default controller is necessarily **not a spell**, so there is no
      CR 112.2 seat for the propagation to carry and writing none is the correct
      answer rather than a tolerated loss. **CR 613.1b** (layer 2,
      control-changing effects) merely *locates* a layer-2 reset and licenses
      nothing about absence. **Two refusals, recorded because this run proposed
      both citations and both are wrong.** **CR 613.1** is the
      characteristic-determination and layer-series rule; it says nothing about
      controllers and is **not** authority for any absence decision here.
      **CR 109.4** is bound by this file's own standing restriction above — the
      *concept* of controllerlessness, **never** narrowing authority — so it may
      not be cited for what an absent controller answers at a `local` site either.
      **This shape adds no CR number to this file's inventory as *authority*.**
      `CR 613.1` does appear in the inventory above, as a one-line **refusal**
      entry on the shape `CR 109.4` already establishes there — recorded because
      the inventory's header is "CR numbers used in this charter" and a refusal is
      a use, not because the shape rests on it.
    - **Which code shape `local` licenses, stated here so no executor decides it at
      an `E0308`.** `local` requires the binding to **be** `Option`-shaped. It
      therefore licenses **widening the binding** to carry the `Option` and
      guarding the write (absence ⇒ **skip**), and it does **not** license a
      projection that discards the absence *before* the binding and leaves the
      binding un-`Option`-shaped. That is not a rules objection — CR 112.2 makes
      the discard behaviourally correct — it is an **authority** objection: such a
      projection propagates into a destination that is not `Option`-shaped, is
      therefore outside this term's head, and no other term in this closed
      vocabulary fits it, which would leave it unclassified and reding. **If a
      plan's measurement prefers that shape, adopting it is a further decision
      revision, not a plan choice** — the same fail-closed route this term's
      escalation trigger takes, and for the same reason.
    - **The adjudication of the `local` shape in this run, so no executor
      re-derives it at an unclassifiable site** — the `cast_controller`
      adjudication two bullets below is a *different* shape's and is unchanged.
      The instance that forced this shape is the
      **layer-2 controller reset seed** inside `derive_layer_characteristics` in
      `crates/engine/src/game/layers.rs`: the `.map(|e| (e.id, e.controller))`
      projections over `state.stack` and over the `resolving_stack_entry`
      `.chain()` arm, collected into a **local** binding that a later line in the
      same body consumes to assign `GameObject.controller`. Per this file's
      standing rule the symbol names are the coordinates; the line numbers and the
      **cardinality** are the plan's to measure and are not asserted here. Three
      facts fix the adjudication. **(1) These are reads**, so preamble (i) does not
      exempt them: they ask "what is this entry's by-default controller?" and the
      answer is a value. That the value is later *used* to set a different seat
      does not convert a read into a write — if it did, every term-3 and term-6
      site would also be a write, since each likewise ends in something being set.
      **(2) The consuming assignment is a member of no key**: it assigns
      `GameObject.controller`, a different field on a different type from the field
      this run governs, names no write authority, and is not CR 901.10b's planar
      handoff — which is why limb (ii) asks for an absence behaviour and not for a
      key. **(3) Neither term-5 warrant kind is available.** `5-K` states a
      condition the facts refuse: no construct on either projection's path excludes
      the controllerless kind before the read. And `5-P` refuses itself here, since
      it "is available only where a fallback would be and an `Option` widening
      would not" — and at a local binding an `Option` widening **is** available,
      which is precisely what this shape licenses. Term 6's meaning obligation
      holds — the widened binding's `None` means exactly "this stack entry has no
      by-default controller" — so the escalation trigger stated below does not fire
      and `local` is what closes the site. **No destination declaration changes and
      no scope extends**: the body is already inside this phase's scope rule, which
      is a subsystem rule rather than a file inventory.
  - **`delegated` — the discharge, added in round 10 on the user's decision. A
    precondition on whether the closure obligation is live, not a fourth shape and
    not a renumbering.** Term 6 stays term 6 and the closure obligation still has
    exactly **three** shapes, each unchanged. What round 10 adds sits one step
    earlier than a shape choice: the question *whether the obligation is live at this
    site at all*.
    - **The precondition.** The closure obligation exists to answer one hazard — a
      propagated value leaves the population and its consumers total it into a seat
      with nothing reding. That hazard is created **where the governed field is
      read**. So the obligation is **not live** at a term-6 site whose propagated
      controller value **arrives solely from another reader-key authority whose own
      term-6 closure obligation holds**: the governed field's propagation was already
      closed where the field was actually read, and this site propagates a value that
      is already closed. The obligation is **discharged by that inner authority**. No
      shape is chosen, and none of the three is stretched to fit.
    - **Why this is not a fourth shape.** A shape answers the one structural question
      the closure obligation asks — **what makes the propagated value's consumer set
      enumerable**; `keyed` answers it with a name that joins the reader key, `local`
      with a lexical bound. The discharge **does not answer that question**: the
      delegating site's own consumers remain non-enumerable. A disposition that fails
      the defining question of an axis cannot be a point on that axis, and admitting
      it as one would make the axis mean less at its three real points. That
      non-answer is not hidden: it is exactly the exposure claim 6(e)'s delegating-
      wrapper residual bullet states and attributes.
    - **Why this is not a qualification of `keyed`.** `keyed`'s defining property is
      that *every consumer of the propagated value* is itself a population member
      carrying a term. At a wholesale-delegating wrapper that property is
      **measurably false**. Admitting such a site under `keyed` would make the word
      false at the site, and it would force the mechanical limb that checks a `keyed`
      claim — the destination's own name being present in the reader key — to be
      weakened for the genuinely `keyed` members too. The narrowing must cost those
      members nothing, and as a precondition it costs them nothing.
    - **Discharged when both limbs hold.**
      - **(i) Soleness.** No rung of the site's enclosing authority reads the
        governed field **directly**; every rung that contributes a governed-field
        value does so through the **one named** inner authority. A rung that answers
        from a **different seat** — a `GameObject`'s live controller, a last-known
        snapshot, a live row — is not a governed-field read and does not defeat
        soleness. Such a rung is what widens the authority's **subject class**, and
        the subject-class widening is carried by the residual, not by this limb.
        **This limb is also what keeps the discharge from reaching a wrapper that
        reads the field itself:** a wrapper whose own body calls the by-default
        accessor makes a direct governed-field read, fails soleness, and must still
        satisfy the obligation in one of the three shapes — so **its reader-key
        needle remains necessary, and the discharge neither excuses it nor makes that
        needle redundant.** The discharge is therefore self-limiting to sites that
        make no governed-field read at all, which is the second reason it is a
        precondition on the obligation rather than a shape of it.
      - **(ii) Inner enforcement.** The named inner authority is itself a term-6 site
        whose closure obligation **holds in one of the three shapes**, and its own
        name is present in claim 6(a)'s reader key — which is also what makes the
        delegating line a reader-key member carrying its term where it sits. This
        limb is therefore **exactly as strict as the `keyed` shape's**, applied to
        the **inner** name instead of the outer one. A discharge claimed against an
        inner authority the reader key does not hold is not a discharge.
    - **The meaning obligation at a delegating site — resolved here, in the form
      term 6's other adjudications use, so this disposition's status is no longer
      left open where theirs are settled.** A delegating authority's subject class is
      **wider** than the governed field's: its rungs answer for objects the governed
      field says nothing about, and that widening is the one limb (i) already names
      ("Such a rung is what widens the authority's **subject class**"). Under the
      indexing term 6's meaning obligation carries, that is exactly the case the
      indexing settles. **Term 6's meaning obligation holds** at a delegating site —
      the delegating return's `None` means "no controller is known for this object",
      which is what an absent controller means about the subjects *that authority*
      answers for — **so the decision-revision trigger stated with term 6 does not
      fire there.** The obligation is satisfied by indexing and not by exception: a
      delegating authority whose `None` could arise while a controller **is** known
      for a subject in its own class fails it like any other.
    - **What the resolution does not absorb, stated because running the two together
      is the misreading available here.** The **by-default/unknown distinction is
      carried entirely by claim 6(e)'s delegating-wrapper residual**, exactly as that
      bullet states it, and **nothing about that residual changes**: not its content,
      not its **fail-open** direction, not its attribution to **3c**. The indexing
      settles what a delegating authority's `None` *means for that authority*; it
      says nothing about whether a consumer whose handling is seat-correct for
      "unknown object" is thereby seat-correct for "controllerless object". That is a
      different question, it is the whole content of the residual, and a reader who
      takes the indexing to have closed it has read it as wider than it is.
    - **What a `delegated` tag's meaning sentence must name, adjudicated here so no
      executor decides it at a re-tag.** The sentence must name **the subject class
      the `None` is indexed to**, in the delegating authority's own words — "no
      controller is known for this object", or that authority's equivalent — and must
      say that *that* is what an absent controller means for **this** authority. The
      narrower sentence "the same meaning as an absent **by-default** controller" is
      governed by **subject class, not by the arity of the authority's rungs** —
      **charter round 12 re-keys this clause onto subject class**, which is the axis
      this run has measured, in place of the multi-rung/union explanation the round
      that wrote it used. **The rule: the by-default qualifier is unavailable exactly
      where the subject class of the authority's `None` leaves the
      governed field's class, and available where it does not.**
      Where the subject class leaves that class, the authority's
      `None` answers for things an absent by-default controller says
      nothing about, so the by-default sentence claims more than the site provides;
      where the subject class stays inside it, the `None` *is* an absent by-default
      controller and the by-default sentence is exactly right. **Arity is not the
      test, and keying on it would be wrong in both directions.** A delegating
      authority with a **single** rung satisfies limb (i)'s soleness trivially —
      soleness nowhere requires a second rung — and its `None` is precisely the inner
      authority's, so a prohibition keyed on multiplicity would forbid the one
      accurate sentence available to it. In the other direction, an authority several
      of whose rungs all answer for subjects inside the governed field's class keeps
      its subject there, and the qualifier stays available to it. Dropping the
      qualifier **without** naming the wider subject still claims less than the
      obligation requires. **Naming the subject class is the operative requirement**;
      the qualifier then follows from the subject-class test just stated and is not a
      separate test of its own, and nothing here adjudicates any other disposition's
      sentence — so an executor at a re-tag reads one rule here and not a
      prohibition it must afterwards discount. **This is the rule the landed wording
      already follows**, which is why re-keying costs no tag its sentence: across the
      term-6 tags now in the tree, every sentence carrying the by-default qualifier
      belongs to a destination whose `None` is routed solely from the by-default
      accessor on a `StackEntry`, and every sentence that drops it belongs to a
      destination whose `None` can be produced by an arm answering for something
      outside that class. **The correlation is on the subject class of the `None`,
      not of the value.** An authority whose body applies no zone filter —
      `stack_object_controller` — can take its *value* from an off-zone object row,
      which its own in-code annotation records as a known limitation out of this
      run's bounds, while its **absence** is still routed solely from the by-default
      accessor on a `StackEntry`; and because the meaning obligation speaks only of
      the `None`, the `None`'s subject class is the operative one. The routing claim
      is **one-way and not biconditional**: such a destination's `None` **can arise
      only from the by-default arm** — which is *not* the converse claim that an
      absent by-default controller makes the destination `None`, since where the
      object row answers, that arm is not taken and the by-default accessor is never
      called at all. The
      charter fixes which sentence a `delegated` disposition owes; the plan's census
      fixes its spelling.
    - **What a delegating site's tag declares — stated so the census can assert it
      mechanically and without a per-site exception.** A term-6 tag's **disposition
      declaration** is drawn from a set **closed at four**: the three closure shapes,
      plus `delegated` **naming its one inner authority**. Each member of that set
      carries its own mechanical limb, and **no member's limb is weakened by the
      addition** — a `keyed` declaration is checked against the presence of the
      destination's own name in the reader key, and a `delegated` declaration against
      the presence of the **named inner authority's** name there. A delegating site
      therefore **passes a cardinality-free grammar assertion legitimately**, by the
      inner authority's own needle, rather than by a hand-written exception; and it
      **reds** if its declaration names an inner authority the reader key does not
      hold, or if that needle is later removed, or if the declaration names no
      member of the closed four. **What that red list does not check, and what
      carries it instead.** All three reds are membership tests on the **declared**
      name; none checks the declaration's **correspondence** to the body — that the
      inner authority named is the one the body actually delegates to. A
      non-corresponding declaration is a **limb (i) failure** and not an escape from
      the obligation: limb (i) already requires every contributing rung to deliver
      its value through "the **one named** inner authority", so correspondence is an
      obligation this disposition already carries. What it is not is something the
      grammar assertion can see, so it **rides on the same phase-1-measurement /
      phase-2-privacy pair that carries limb (i)** — and the two halves of that pair
      are **not** equally strong here, which is why this is stated rather than left
      implied. In **phase 1** correspondence is established by **measurement**,
      exactly as soleness is. After **phase 2** privacy guarantees the discharge's
      **substance** but not the declaration's accuracy: any governed-field value
      reaching the body must come through the accessor family and therefore through
      some reader-key member carrying its own term-6 disposition, so the propagation
      is closed where the field was read whichever authority that is — but a
      declaration naming a *different* needle-holding authority still passes every
      membership test above. Its cost is therefore **bounded to the record**: it
      sends phase 3's limb-(ii) re-check to the wrong needle. **What makes that bound
      hold rather than merely be asserted — stated in charter round 12, because the
      bound is what this disposition rests on and the round that stated it left its
      support unmade.** Phase 3's term-6 leg is owed for **every site the census
      classifies term 6**, not for a declaration-selected subset. So the authority the
      body **actually** delegates to is swept by that leg **independently of what any
      declaration names**: it is a census-classified term-6 site in its own right, and
      its own disposition is re-checked under its own heading whether or not anything
      points at it. And limb (i)'s re-check, in the form phase 3's leg states, asks of
      the **body** — that no governed-field value arrives other than through the
      declared authority — rather than of the declaration. **A mis-naming therefore
      cannot produce a false green:** the substance it would have to hide is reached
      twice over, once at the real authority's own row and once by limb (i) at the
      delegating site. What it produces instead is a **misrouted row** — the right
      needle checked under the wrong heading. **That bound is the
      claim, and it is worth stating because this class is open in the direction this
      run pushes**; a reader auditing the red list must not read its silence as a
      correspondence check. **A hand-written per-site exception list is not an
      admissible way to admit a `delegated` site** — that would reinstate exactly the
      unenforced claim this revision removes. The charter fixes this obligation; the
      plan's census fixes its spelling, including how limb (i) is seen. The grammar
      assertion this obligation makes writable **asserts no count**, per this file's
      standing rule.
    - **The class this covers, since a disposition built for one site would fail the
      project's own test.** The discharge is keyed on a **structural relation between
      two reader-key members** — one delegates its governed-field read wholesale to
      the other — and on no property of any single site, any subject or any zone. Its
      class is every present and future authority that delegates wholesale to a keyed
      one, and claim 6(a)'s reader key is itself what enumerates that class. The class
      is **open in the direction this run pushes**: routing reads through named
      authorities is phase 1's entire goal, so wholesale delegation *between* named
      authorities becomes more common as the run proceeds, not less. Per this file's
      standing rule the symbol names are the coordinates; **how many sites this
      disposition reaches is the plan's to measure and is not asserted here.**
    - **Why CLAUDE.md's categorical-boundary rule is satisfied rather than
      sidestepped.** The declined fourth shape would have been keyed on the wrapper's
      **subject class** — a cross-subject-class unification at the **leaf-reference
      layer**, which that rule places at a higher layer instead. The discharge is
      keyed on **where the governed field was read** and says nothing about any
      subject. The cross-subject-class question is consequently **not unified here at
      all**: it is named and attributed, as the residual, which is where that rule
      says it belongs.
    - **The rule that makes the absence answer correct.** Unchanged and not
      re-derived: **CR 112.2** — the by-default-controller sentence together with the
      closing "Every spell has a controller" — already governs what an absent
      by-default controller answers, and the discharge **moves no absence answer**;
      it relocates nothing but *where the obligation is discharged*. **This
      disposition adds no CR number to this file's inventory in any role**, and
      neither standing refusal is disturbed: **CR 613.1** is not authority for any
      absence decision here, and **CR 109.4** is not narrowing authority. A
      delegating site's **pre-existing in-code CR annotations** — including the
      `CR 109.4` one this file's inventory already governs, and the last-known-
      information annotations it sits beside — are **preserved existing
      annotations**, used legitimately to reason about *which* controller a live read
      returns, and are in bounds. **Round 10 names no CR number this file's
      inventory does not already carry**, which is why it owes that inventory no
      entry.
    - **The adjudication of the discharge in this run, so no executor re-derives it
      at an unclassifiable site.** The `local` adjudication above and the
      `cast_controller` adjudication in the next bullet are *different* dispositions'
      and are unchanged. The instance that forced this one is
      **`last_known_permanent_controller`** in
      `crates/engine/src/game/ability_utils.rs`, whose live-on-stack rung is
      `return stack_object_controller(state, entry)`. Three facts fix the
      adjudication. **(1) Limb (i) holds.** Only that rung touches the governed field
      and it delegates **wholesale**; the authority's other rungs answer from a
      battlefield `GameObject`, from the LKI cache and from the live row, none of
      which is a governed-field read — so the authority never reads
      `StackEntry`'s by-default controller itself. **(2) Limb (ii) holds.**
      `stack_object_controller` is itself a term-6 site whose closure obligation holds
      in the `keyed` shape, and its name **is** in claim 6(a)'s reader key — which is
      also why the delegating line is **already** a reader-key member carrying term 6,
      by that needle. **(3) All three shapes are unavailable, and not merely
      inconvenient.** `terminal` fails because the value is read back into seat
      decisions; `local` is structurally unavailable, the destination being a function
      return rather than a binding scoped to one body; and `keyed` **does not hold**
      — not "holds but unenforced" — because the shape requires the destination's own
      name to *join* the reader key and this authority's name is not in it. **So this
      site's disposition is `delegated`, not `keyed`**: a tag claiming `keyed` here
      asserts self-maintenance the instrument does not provide, and correcting it to
      the discharge is what this revision licenses. **Adding this authority's own
      needle was considered and is not the route.** It would make every further
      occupancy of the name a reader-key member, and the measured population includes
      an occupancy inside **`declined_search_parent_controller_available`** in
      `crates/engine/src/game/effects/mod.rs` that asks *"is a controller
      **available** for this target?"* — a `find` predicate whose absence behaviour is
      benign and fail-closed but whose question is **none of the six**: not a seat
      question (1a/1b), not a relation (2), not a representation (3), not a key fold
      (4), not assert-present (5) and not propagation (6). It would therefore be an
      **unclassified member and would red**. The vocabulary's closure is load-bearing
      and there is deliberately **no seventh question**; minting one to admit that
      occupancy is the move this charter refuses, and the discharge is what makes the
      needle unnecessary rather than what suppresses its consequence. **No destination
      declaration changes and no scope extends**: the delegating authority, the inner
      authority and every occupancy named here are already inside this phase's scope
      rule, which is a subsystem rule rather than a file inventory.
    - **What keeps limb (i) true after phase 1 — and the one window in which it is
      not self-maintaining, stated rather than implied.** After **phase 2** the field
      is private, so a governed-field read newly added inside a delegating
      authority's body must call the accessor family and thereby becomes a
      **reader-key member needing its own term**: that is how a soleness breach reds
      without anyone having to recognise its shape. In **phase 1** the field is not
      yet private, and claim 6(a)'s defining-module field key reaches only the type's
      declaring file, so in that window soleness is established **by measurement** in
      the phase-1 plan rather than by a standing detector. This needs no new phase and
      no new key: **phase 2**'s privatization is what makes the limb
      self-maintaining, and **phase 3**'s term-6 leg is where the disposition and
      both its limbs are re-checked.
  - **The adjudication of this shape in this run.** The charter adjudicates the
    shape rather than leaving it to an executor at an `E0308`. Its live instances
    are the propagations of a stack entry's controller into a
    `cast_controller`-shaped destination, whose existing `None` already means
    "caster unknown / hand-built fixture" and is consumed through a fallback to
    the **live** controller on the `active_spell_resolution` teardown that
    CR 800.4a's path executes; claim 1's measurement reports how many instances
    there are. The two obvious repairs are both wrong — **flattening** makes a
    controllerless entry indistinguishable from the fixture default, so the
    teardown fires on the wrong player's departure; **nesting** widens a
    destination declaration for no rules reason. The correct term is **(5)**, not
    (6): those authorities' subject is a resolving **spell**, so CR 112.2 makes
    the controller necessarily present there, and each site narrows with a
    CR 112.2-citing assertion. CR 601.2a is annotated alongside, because it is
    what makes the propagated caster a *historical* fact that a later control
    change does not revise — which is why conflating its `None` with an absent
    controller would be a rules error and not merely a shape error. **No
    destination declaration changes and no scope extends**: the destination's
    declaring file, the writing authorities and the consuming teardown are all
    already inside this phase's scope rule, which is a subsystem rule rather than
    a file inventory. If the plan's own measurement finds a term-6 site where the
    destination's `None` genuinely differs **and** no kind warrant licenses term
    5, that is a decision revision, not a plan choice.
- **A rider on terms 1 and 2, not a term of its own: aggregate and
  transformation direction.** Where a predicate sits under a quantifier, **a
  negation, or any other transformation whose absence answer can move opposite to
  the predicate's**, the plan states what absence does to the **enclosing
  expression** as well as to the predicate. The two can move in opposite
  directions — a universally quantified affirmative is flipped by an absent member
  while an existentially quantified one is not, and a negation flips every
  absence-⇒-false predicate it encloses. Round 2 carried this as its own taxonomy
  row scoped to quantifiers; under the vocabulary it is a property of the
  enclosing expression, not a new question, and the scope extension to negation is
  what closes the exclusion-shaped gap at the expression level that term 1b
  closes at the question level.
- **The vocabulary's closure is load-bearing and there is deliberately no seventh
  question.** In particular there is **no term for totaling the `Option` back into
  a seat** — no `unwrap_or`, no `unwrap_or_default`, and no `expect` or plain
  `unwrap` without a named
  term-5 warrant (5-K or 5-P; **5-P is a warrant, not an exemption** — it licenses
  the assertion and forbids the fallback exactly as 5-K does), no complement of
  term 1a standing in for term 1b or term 2. A read for
  which no term is correct cannot be classified, so it reds, and the escalation
  route is a charter decision revision. That absence is the instrument. The write
  is not a counterexample to the closure: it is outside the vocabulary by
  preamble (i), not unclassifiable within it.

**9. That no behaviour changes, argued per vocabulary term rather than per site or
per spelling.** Every accessor is total over the pre-change field, so each
rewritten site is provably equivalent *for a present controller*; and for each
term the plan states the one-line argument why (terms 1a, 1b and 2:
`Some(p) ⋈ Some(q) ⟺ p ⋈ q`; term 5: the assertion holds by the site's named
warrant — by the kind warrant at a 5-K site, and at a 5-P site by the
precondition that no production path can yet deliver a controllerless object, for
which behavioural identity in this phase is unconditional because no such object
exists in it at all; terms 3, 4 and 6: the value reaching the destination is
byte-identical). The
write authority's phase-1 equivalence is argued the same way: it writes the same
value at the same site. The argument is per term because the terms are finite and
the sites are not.

### This phase owns closing the controller-read hazard class

This is the task's highest-consequence risk and the charter assigns it here,
because this is the phase in which those sites are rewritten — the accessor, its
narrowing vocabulary and every call site are one edit and must not be separated.
**But atomicity is necessary and not sufficient:** within this phase a site may
still be written with a wrong or missing narrowing, it compiles, and nothing
reddens, because no controllerless object exists until phase 3. The behavioural
proof is therefore `DEFERRED(phase 3)` and this phase's own proof must be
**structural**.

**Acceptance row, stated in form-independent terms:** an instrument over the
declared population of claim 6 — all three keys — that is sharp under **three
mutations, none of which names a syntax**:

- **M1 — unclassified addition.** Add one member of any key anywhere in the
  declared population, carrying no classification. The instrument reds, naming
  the file. This is the mutation that closes the class: it does not ask what the
  new site's shape is, so a spelling nobody has thought of reds on arrival.
- **M2 — classification removal.** Remove one already-classified member's
  classification, leaving the read (or write) in place. The instrument reds. This
  is what keeps the classification from decaying into a comment nobody checks.
- **M3 — same-file substitution.** Add one unclassified member and remove one
  classified member **in the same file**, so an exact per-file multiset is
  unmoved. The instrument still reds.

Each mutation is run against **each key**, including the defining-module key and
the writer key — a mutation proven on the reader key alone leaves the two keys F1
and F4 added unproven.

Round 2's polarity mutation — rewriting an affirmative comparison into its
negative form — is **retained in a named role**: it is a vocabulary-adequacy
worked example rather than the sharpness condition, because it can only reach
terms 1 and 2 and says nothing about terms 3–6. The behavioural consequence it was
the only instrument for is now carried by phase 3's CR 117.3d leg, which is where
the exclusion-shaped hazard becomes observable.

**Vocabulary-adequacy evidence** → `phase-charter-rationale` §R9, which records
each spelling review found across three rounds, the term it maps to, and that the
vocabulary absorbed all of them while gaining one parameterization and no new
question.

**What the charter freezes and what it does not.** Frozen: the obligation, the
three population keys, the vocabulary with its preambles and CR warrants, term
6's two obligations, the named residuals of claim 6(e), and the three sharpness
mutations run per key. **Not** frozen: the mechanism. The phase plan adjudicates
between (a) a source census over the population, classifying every member and
failing closed on an unclassified or re-spelled one — the shape the repo already
uses for this class of guard, including for its own producer guard — and (b) a
return type whose API admits only the vocabulary's terms. (a) is sufficient for
M1–M3 and is the cheaper path; (b) raises the floor by making terms 1 and 2's
wrong spellings unrepresentable, but it cannot reach terms 5 and 6 (an assertion
and a propagation are both legal API uses), so **(b) does not substitute for (a)**
— if the plan takes (b) it takes it *in addition*. Either arrangement is
acceptable if it meets M1–M3 over all three keys.

### Verification plan

- `cargo fmt --all`; then `clippy --workspace --all-targets` (excluding
  `feed-scraper`, `phase-server`) `-D warnings`; then the full nextest run over
  `phase-engine`, `phase-ai`, `manabrew-compat`, `server-core`, `engine-wasm`,
  `phase-llm`. Green tree + **the entire existing suite unchanged and green** is
  the primary signal: this phase asserts behavioural identity, so any red is a
  defect in the sweep.
- Unit assertions on the new API, co-located with the type: each reader's verdict
  for "mine" and "another's" pinned together so neither can drift. The
  controllerless leg of each is `DEFERRED(phase 3)`.
- The structural population census above, proven sharp by **M1, M2 and M3
  individually, on each of the three keys**, over the declared cross-crate
  population, with claim 1's compiler measurement cross-checking that the reader
  key's population contains every site the compiler found.
- **The term-5 `5-P` roster and its two tripwires** (claim 8, term 5). The census
  declares every `5-P` site with the roster's measured cardinality and fails
  closed on an undeclared one; each such site's assertion message names the
  phase-ordering warrant and **3c**. The roster's cardinality is the plan's to
  measure, not this charter's to assert, and it is carried into the commit message
  so 3c inherits a figure rather than a search. **A zero-cardinality roster is a
  valid outcome and is still declared**, so the mechanism exists before the first
  site needs it. This bullet adds no key: the roster is a property *of* the
  reader key's members, and M1–M3 over that key are what make it sharp.
- The claim-7 differential cache-key assertion on `quick_state_hash`, with
  `search_position_hash`'s phase-1 identity recorded as its corollary.
- `node scripts/check-protocol-version.mjs` must pass **unchanged** — this phase
  touches no protocol surface, and the checker passing without edits is the
  evidence.
- No TypeScript or vitest surface is in scope; `pnpm run type-check` is not
  required.
- Coverage is unchanged: no Oracle text is newly accepted or deferred, so no
  strict-failure tag and no `data/coverage-report.json` movement.

### Deferrals

- `controller: Option<PlayerId>`, the serde attributes,
  `StackEntry::combat_damage`, the field's privacy → **phase 2** (privacy) and
  **phase 3** (the `Option`).
- Every construction-site rewrite, **including the literals inside the type's
  declaring file that privacy never binds** → **phase 2**. The construction half
  of claim 1's pass-2 error list is handed over as a measurement, not discarded.
- `StackResolutionEntryFence.controller`, `StackEntryDisplay.controller`, the TS
  mirror, the frontend badge, the out-of-engine `None` representations →
  **phase 3**.
- The behavioural proof of claim 8's vocabulary — every term's absent-controller
  answer, including the relation-helper narrowing, the exclusion-shaped
  expression's answer and the assert-present warrant — → **phase 3**.
- Parent-charter test rows **1** and **2** → **phase 3**; row **3** →
  **phase 4**. All three are `DEFERRED` here, with the landing phase named: no
  controllerless object is constructible in this phase, so no row can exist.
- The replay and persisted-restore admission gates, the new replay-invariant error
  variant, and the **exhaustive kind match inside the write authority this phase
  creates** → **phase 4**.
- **Bump #1** → **phase 4**. This phase must not touch `PROTOCOL_VERSION`.
- Beyond 3a-II entirely: pushing any `CombatDamage` object,
  `PendingCombatLifelink.origin`, the manabrew `UnsupportedCapability` registry
  entry → **3c**; `DamageSourceRef` / `damage_source_view` / `LKISnapshot` fields
  → **3b**; Bumps #2 and #3 → 3b/3c; the policy module, gate flip, preset
  registration and `cargo ai-gate` → **3d**; folding the controller into
  `StackObjectClass` → **not in this run** (D9(b)); claim 4 establishes it stays a
  small edit if a later axis wants it; any teams-aware change to the relation
  sites' opponent semantics → **out of scope for this axis** (term 2's obligation
  is absence-⇒-false, which is orthogonal to how the relation itself is
  computed).

---

## Phase 2 — Privatize the field and route every construction through the constructor

### Goal

`StackEntry.controller` becomes private, with a single public constructor taking a
`PlayerId`. **Every construction site is rewritten to call it — in and out of the
defining module.** The out-of-module half is what privatization forces. The
in-module half is forced by nothing this phase does — privacy does not bind the
declaring file, so a struct literal there keeps compiling untouched — and is in
this phase's goal regardless, for two reasons: phase 3's widening reds every one
of those literals by type, and phase 3 is the phase that must carry **no**
mechanical substitution. The field's **type does not change**, no serialized shape
changes, and `PROTOCOL_VERSION` is not touched.

This phase carries **zero judgement**: it is one mechanical substitution, and its
green tree is simultaneously the completeness proof for phase 1's read sweep
**outside the defining module** — a private field stays readable throughout
`crate::types::game_state` and its descendants, so in-module reads rest on phase
1's instruments and not on this phase's privacy boundary. Phase 1's obligation is
that every in-module read was routed and that the only survivors of the
defining-module key are the accessor and write-authority bodies; **this phase's
goal requires the plan to name the surviving in-module members it accepts and
which instrument covers each.**

### Scope rule

- `crates/engine/src/types/game_state.rs` — the field's privacy and the
  constructor.
- `crates/engine/src/`, `crates/engine/tests/integration/` — construction sites.
  This includes the type's **declaring file** and the inline `#[cfg(test)]`
  module(s) inside it, which is where the in-module half of this phase's goal
  lives; that file is already a path on this phase's list and the inline modules
  add none.
- `crates/phase-ai/src/`, `crates/engine-wasm/src/`, `crates/server-core/src/`,
  `crates/manabrew-compat/src/`, `crates/phase-server/src/` — construction sites.
  `crates/phase-llm` is absent **by measurement rather than by oversight, if this
  phase's own measurement agrees with phase 1's**: it is expected to hold readers
  (phase 1) and no constructions, and the plan reports the measurement rather than
  inheriting the expectation. If it does hold one, the scope extends by it as a
  compiler-forced path.
- **Out of bounds:** the field's declared type; any accessor semantics or
  narrowing vocabulary (settled in phase 1); any protocol surface; `client/`.

### Claims this phase must establish

1. **The complete construction-site set, and that it contains no destructuring
   pattern that binds the controller.** If any such site exists, it is a **read**
   and therefore phase 1's work: the plan reports it as a phase-1 escape rather
   than rewriting it here, because rewriting it would introduce an expression
   claim 3 forbids, and because such a pattern reds under phase 1's own rename
   instrument (E0026/E0027) and so was already in that phase's population.
   Measurement: the compiler's error list after privatization, classified — which
   reaches the **out-of-module** half only, because privatization cannot red an
   in-module construction. The in-module half is **claim 7's**, with its own
   instrument.
2. **That every functional-update-syntax (`..base`) construction is rewritten
   rather than adapted** — `..base` is illegal across a privacy boundary
   regardless of constructor shape, and it is rename-invisible, so it must be
   enumerated by the compiler, not by grep.
3. **That no site's controller *value* changes.** Measurement: a scripted
   equivalence check over the diff — every rewritten site passes the same
   expression in the same argument position. The reviewer's instruction is that
   this diff contains no expression that was not already present.
4. **Whether a pre-existing test helper gave a combat-damage entry a false
   controller value.** If so, the plan records that this phase corrects a value
   3a's tests asserted against, and names it in the commit message.
5. **Whether phase 1's population census covers test sources, or explicitly
   excludes them — reported per key.** Measurement: read the census's own scope
   declaration, which per phase 1's claim 6(a) declares a *crate* boundary on the
   reader key, a *file* boundary on the defining-module key and a *name* boundary
   on the writer key. This claim reports the test/production axis on every key,
   not on the reader key alone. Either answer on either axis is acceptable; an
   unstated one is not. Note that privatization does **not** shrink the census's
   population on any key: all three are source-text-scoped, so they keep reaching
   what privacy never breaks — and equally, privatization adds no reach, which is
   why this phase's green tree is not presented as covering the defining module.
6. **That `crates/phase-server`'s site is edited although it cannot be compiled
   locally**, with CI named as its only verifier in the commit message.
7. **That the construction population inside the type's declaring file was
   enumerated by an instrument that reaches it, and that every member was
   rewritten.** Privatization is not such an instrument and the plan must not
   present it as one: a private field stays constructible by struct literal
   throughout `crate::types::game_state` and its descendants, including that
   file's inline `#[cfg(test)]` modules, so the error list claim 1 measures is
   empty for the declaring file **by construction** — the same blindness
   claim 6(a)'s defining-module key answers on the read side. Two instruments
   reach this population; the plan uses at least one and names which. **(i)**
   Phase 1's claim-1 pass-2 field rename over `--all-targets`, whose construction
   half that claim hands over, re-run here if the plan prefers its own
   measurement: a literal naming the field fails `E0560`, and those errors appear
   on the **test** target while the lib-only pass stays silent, so the plan states
   which targets it built — a plan that builds only the lib target will report an
   empty population and be wrong. **(ii)** An extension of claim 6(a)'s
   defining-module field key from field *accesses* on a `StackEntry` receiver to
   field-name occupancies in a **construction position** in that file: a second
   key of an instrument phase 1 already owns, not a new instrument. If the plan
   takes this route it says so, because that key as chartered is read-shaped and
   does not reach a literal. A grep is a cross-check on either route, never the
   instrument. The plan reports the count **it** measures; this charter asserts
   none and inherits none. A member that turns out to be a destructuring
   **pattern** rather than a literal is claim 1's phase-1 escape, reported and not
   rewritten here. This instrument is a **one-shot measurement**, not a standing
   detector; the standing proof is phase 3's green tree, below.

### Verification plan

- Green tree is the discriminating signal and it is a *two-sided* one: it proves
  this phase's sweep complete **outside the defining module** — both halves,
  reads and constructions — **and** phase 1's read sweep complete over the same
  surface; the in-module residue is the acceptance this phase's goal requires the
  plan to name, under phase 1's instruments, and the plan must not present the
  green tree as covering it.
- **Green tree here is not the completeness proof for the in-module construction
  half**, for exactly the reason it is not for the in-module reads: privacy does
  not bind the declaring file, so an unrewritten in-module literal still compiles.
  That half's completeness proof is **phase 3's** green tree, where the widening
  reds every surviving bare-seat literal (`E0308`, on the test target). This is
  the construction-side mirror of the 1→2 read seam §0 A2 describes, it is a
  dependency-seam acceptance in the same sense, and phase 3's goal states what its
  executor does if that red appears: report a phase-2 escape, not spell `Some(..)`.
- The whole existing suite, unchanged and green. No new behavioural test: there is
  no new behaviour.
- Phase 1's population census still green, and still sharp under M1–M3 **on each
  of its three keys** after privatization — the plan re-runs the mutations rather
  than assuming a landed instrument stayed sharp across a privacy change
  (extended to test sources where claim 5 says a key covers them).
- Phase 1's cache-key differential assertion still green — this phase changes no
  read, so a red here is a mis-scoped edit.
- `cargo fmt --all`; full workspace clippy; full nextest run as in phase 1.
- `node scripts/check-protocol-version.mjs` unchanged and green.
- Parent-charter rows 1 and 2 `DEFERRED(phase 3)`; row 3 `DEFERRED(phase 4)`.

### Deferrals

Everything phase 1 deferred that phase 1 did not land, unchanged in attribution:
the `Option` and `combat_damage` → phase 3; the fence, display, TS and frontend
surfaces and the out-of-engine `None` representations → phase 3; the behavioural
proof of phase 1's vocabulary → phase 3; the admission gates and the write
authority's exhaustive kind match → phase 4; **Bump #1** → phase 4 (this phase
must not touch `PROTOCOL_VERSION`); the 3b/3c/3d items as listed in phase 1,
including `StackObjectClass` → **not in this run**.

---

## Phase 3 — Widen the controller to `Option` across every serialized surface

### Goal

`StackEntry.controller` becomes `Option<PlayerId>`; a second constructor that
takes the combat-damage payload directly is the only way to produce `None`, making
"no controller **iff** the kind is combat damage" a type-level fact at every
construction site rather than a convention — which the CR 112.2 / 113.8 /
603.7d–g warrant in §0 establishes at rule level. The two sibling serialized
surfaces that the type change forces — the resolution fence's captured controller
and the display projection's controller — widen in lockstep, with their TypeScript
mirror and the one component that renders a seat from them. The three out-of-engine
consumers that must *represent* absence rather than invent a seat are made
`None`-safe. No construction site and no read site changes, because phases 1 and 2
already made every one of them `Option`-shaped or constructor-mediated —
**including the construction sites inside the type's declaring file, which privacy
never bound and which phase 2's goal and claim 7 therefore own**. The widening is
confined to the constructor bodies, the accessor bodies and the serialized
surfaces named below. If this phase's executor nevertheless meets a
construction-site type error, that is a **phase-2 escape and is reported as one**
— never repaired by spelling `Some(..)` at the site, which is the single spelling
the parent charter's constructor decision exists to prevent and the reason this
phase is ordered after phase 2 at all.

**This is the first phase in which a controllerless object exists**, so it lands
the behavioural legs that were structurally impossible earlier — including the
proof of every term in phase 1's narrowing vocabulary.

### Scope rule

- `crates/engine/src/types/game_state.rs` — the field type and serde attributes,
  the second constructor, the accessor bodies, the resolution fence's controller
  and its capture.
- `crates/engine/src/types/game_state_size.rs` — the compile-time size ceiling
  (which must **not** be widened) and its measured-size table row. **Whether the
  widening moves that row's measured middle column is phase 3's claim 6 to
  establish, not a fact this charter asserts**: `StackEntry`'s tail padding may
  absorb the one byte `Option<PlayerId>` adds. The plan re-runs the module's own
  documented `-Zprint-type-sizes` measurement, records the figure it measures, and
  edits the row only if that figure differs — never to match an expectation. If
  the row does move, the edit is comment-only and therefore standing-class at
  materialization; if it does not, the file is read and left unedited and the plan
  says so.
- `crates/engine/src/game/derived_views.rs` — the display controller field and its
  projection, preserving the announcement-window guard and its CR 109.4 +
  CR 601.2a comment block verbatim.
- `crates/phase-ai/src/planner/mod.rs` — the direct controller fold and the
  whole-entry JSON fold, each with the reach-guard comment this phase adds.
- `crates/manabrew-compat/src/lib.rs` — the pinned-protocol encode.
- `crates/phase-llm/src/render/game.rs` — the seat label.
- `crates/phase-llm/src/game_decision.rs` — the seventh term-3 destination, a
  stack entry's controller folded into a prompt string. Named here for
  discoverability only: it has zero occurrences in rounds 1–5 of this charter and
  enters by compiler force under the standing-class attribution, exactly as
  `game/scenario.rs` does (the round-6 base-movement record). It is not a scope
  re-argument and it moves no verdict — phase 3's T2 becomes 11 and still fails
  the conjunction.
- `client/src/adapter/types.ts`, `client/src/components/stack/StackEntry.tsx` —
  the mirror and the badge.
- `crates/engine/tests/integration/` — the behavioural rows;
  `client/src/components/stack/__tests__/` — the component row.
- **Out of bounds:** `PROTOCOL_VERSION` and every protocol surface
  (**phase 4**); the replay and restore admission gates (**phase 4**); the write
  authority's kind exhaustiveness (**phase 4**); any change to phase 1's
  narrowing vocabulary or to a site's classification — this phase *proves* the
  vocabulary and does not revise it. A term that proves wrong here is a decision
  revision against phase 1, not a phase-3 edit.

### Claims this phase must establish

1. **That the serde attribute choice leaves every entry the *current* wire can
   already represent byte-identical.** The population is every controller-bearing
   entry — not "every entry this build can construct", which this phase
   deliberately extends with a shape the current wire has no instance of.
   Measurement: a test comparing an ordinary entry's serialization against a
   **literal expected value**, not against a re-serialization of itself. The
   **same measurement discharges the whole-entry JSON fold**, which folds the
   entry's JSON: the serde-attribute choice is an AI-cache-key decision as well as
   a wire decision, and the plan states it as both. This claim is one of **three**
   that phase 4's bump-reason adjudication rests on, and phase 4 must not assume
   any of them — they are handed over as landed tests, not as prose. It is also
   the attribution target for the serde half of phase 1's claim 6(e)
   derive-mediated residual.
2. **That the serde attribute choice converts a previously *required* key into an
   optional one.** This is the fail-open the admission gates in phase 4 exist to
   close; this phase must name it and attribute it, and must not leave it unnamed
   on the assumption that phase 4 will find it again. If the measurement is that
   the key stayed **required**, the plan says so explicitly, because phase 4's
   restore row has no subject in that case (see phase 4's verification plan). This
   is the second of phase 4's three claims.
3. **That the one component that renders a seat already degrades to a neutral
   colour for an absent value**, so that only the badge needs guarding.
   Measurement: read the hook. If it does not, the scope extends by the hook as a
   compiler-forced/standing-class path.
4. **That no new i18n key is introduced.** Absence is the honest rendering;
   inventing a "no controller" label would drag the locale mirrors and their
   parity test into scope for a badge that must not exist. If the plan concludes
   otherwise, that is a decision revision, not a plan choice.
5. **That the out-of-engine encode target has no representation for an absent
   controller**, and that the chosen encoding matches what that protocol's own
   schema already does for an unanswerable id field — never a guessed seat.
   Measurement: read the pinned protocol's type definition. Publishing a new
   unsupported-capability code is **deferred to 3c**, because that registry's own
   prose makes a published code expensive to rename.
6. **That the compile-time size ceiling still holds** without being widened — and
   **what the measured size is after the widening**, since the scope rule defers
   that row's fate to this claim and this charter asserts no figure in either
   direction. Measurement: the `-Zprint-type-sizes` invocation the module's own
   docs already prescribe, run under this phase's cargo-lock wrapper, with the
   before/after `size_of::<StackEntry>()` recorded as a **pair** — the same
   two-in-build-computations form this charter already requires of the cache-key
   assertion, and for the same reason. The table row is edited if and only if the
   pair differs, and the plan reports the pair either way.
7. **That no production path constructs a controllerless entry in this run** — the
   second constructor's only callers are tests until the 3c push and the 3d gate
   flip. This is the premise that keeps the parent's §6 `cargo ai-gate` deferral
   sound past this phase: the keys of every board the gate exercises are unchanged
   by claim 1, and the one key value this run newly creates belongs to a position
   no production path can reach. It is also the third of phase 4's three claims,
   and the one that converts claim 1's bounded population into "no new peer emits
   the uncovered shape". Measurement: enumerate the second constructor's callers by
   compiler-visible reference after it lands, and classify each as test or
   production.

### Verification plan — the behavioural rows land here

- **Parent-charter row 1 (the phase's headline rules claim): a controllerless
  stack object survives a player leaving.** Harness: the public elimination entry
  point called directly, not a cast-pipeline test. Same-board controls, in one
  fixture: the leaver's own triggered ability **is** removed, a surviving third
  seat's object is **not**, and an object the leaver cast but a survivor now
  controls is **not** — so "survived" cannot be satisfied by a sweep that removed
  nothing. Sharpness: mutate the sweep's affirmative comparison into its negative
  form so that an absent controller matches the leaver, and the row reds. Note
  that the *code* this row proves landed in **phase 1**; this is the phase's
  acceptance of a phase-1 seam, which is the defining shape of a dependency seam.
- **Row 1's resolution-frame leg — the behavioural proof of phase 1's term-5
  decision at the propagated-caster sites.** The same harness executes the
  `active_spell_resolution` teardown, which no leg of row 1 as previously
  chartered inspected because row 1's board was the stack. Board: a controllerless
  stack object **and** an active spell resolution whose caster is the leaver.
  Assertions, pinned together: the frame **is** torn down when the leaver departs,
  and is **not** torn down when a *different* player departs while the
  controllerless object is on the stack. Reach-guard: the second leg's board
  carries the same controllerless object, so "not torn down" cannot pass on a board
  where no frame existed. Sharpness: replace the term-5 assertion at the snapshot
  authority with the flattening repair phase 1 rejected, and the second leg reds —
  which is the discriminator between the two repairs, and the reason the term-5
  decision is charter content rather than an executor's call at an `E0308`.
- **Parent-charter row 2: no seat is attributed to a controllerless entry in
  `DerivedViews`.** Same board. Reach-guard: the controlled entries on that board
  report their own seats, so the assertion cannot pass on an empty projection.
  Siblings: a stolen object must still report its **live** controller and not its
  by-default one, and an ability entry must still report a controller per CR 113.8.
  Sharpness: revert the field to non-optional with a default and the row reds on
  seat 0 — which is a real player, which is the whole point.
- **Row 2's frontend leg:** the badge is absent and the seat colour neutral for an
  absent controller, with a paired positive control in the same file rendering the
  badge — so "badge absent" cannot pass on a component that rendered nothing. The
  existing fallback-chain test must stay green.
- **The vocabulary's behavioural legs — one per term, now constructible.** This
  replaces round 2's per-taxonomy-row leg list and is organized by the same closed
  vocabulary phase 1 landed, so a term cannot be proven for one spelling and left
  unproven for another:
  - **Term 1a (affirmative-on-seat):** "mine" is false for a controllerless entry,
    pinned in the same assertion as "mine" being true for an entry I do control.
  - **Term 1b (excluded-from-seat) — the CR 117.3d auto-pass leg, new this round
    and the only place the exclusion-shaped hazard becomes observable.** The
    auto-pass decision for a board whose top-of-stack is controllerless must not
    end the session, paired **on the same board family** with an
    opponent-controlled top that **does** end it — so the negative cannot pass on
    a decision that ended nothing. Sharpness: rewrite the site as the boolean
    negation of term 1a (the minimal post-phase-1 rewrite, which evaluates `true`
    for an absent controller) and the first leg reds. A second leg covers the
    announcement-proposer predicate in the same subsystem, which has the same
    shape and no kind warrant. This leg is what round 2's demoted polarity
    mutation was the only instrument for, relocated from a structural mutation to
    a behavioural assertion.
  - **Term 2 (relation):** "an opponent's" is **false** for a controllerless
    entry, pinned in the same assertion as "mine" being false — so neither can be
    relaxed alone, which is the leg the complement-of-term-1a spelling fails. Two
    sub-legs, because the term has two shapes that fail differently and the
    structural census is least able to reach either: the **bound-and-negated**
    shape, and the **relation-helper** shape, where an opponent-scoped
    stack-object query must **not** match a controllerless entry, paired on the
    same board with a genuinely opponent-controlled stack entry that **is**
    matched, so the negative cannot pass on a query that matched nothing.
  - **The aggregate/transformation rider:** a quantified predicate over a board
    containing one controllerless entry answers as the rider says it does, with the
    same quantifier over a board of only controlled entries as the positive
    control; and a negated predicate's enclosing expression answers as its
    recorded derivation says it does, which is the rider's leg at the expression
    level.
  - **Term 3 (representation):** rows 2 and 2-frontend above, plus the
    out-of-engine encode and seat-label legs.
  - **Term 4 (key fold):** the transposition rows below.
  - **Term 5 (assert-present):** row 1's resolution-frame leg above is the
    behavioural half; the assertion's own unreachability for a spell is argued from
    the CR 112.2 warrant, not tested, and the plan says which it is. For each
    exclusion-shaped site classified **5-K**, the plan states the guarding
    construct and that the guard precedes the read. For each site classified
    **5-P** the leg is different in kind and the plan says so: there is **no**
    behavioural leg available here, because the warrant is the phase order and
    this phase does not break it. What this phase owes instead is (a) that the 5-P
    roster is still green, still sharp under M1–M3, and still carries the
    cardinality phase 1 measured — a roster that silently grew is a phase-1
    escape and is reported as one; (b) that **no behavioural leg this phase adds
    drives a controllerless object into a 5-P site**, since the type now admits
    one in tests while the production precondition still holds — a leg that needs
    to is a decision revision against term 5, not a phase-3 edit; and (c) that the
    roster is handed to **3c** with its re-adjudication obligation intact
    (§5).
  - **Term 6:** this leg is owed for **every site phase 1's adjudication leaves
    carrying term 6, as the census reports them**. Per this file's standing rule the
    symbol names are the coordinates, and the set is the census's to report rather
    than this leg's to assert. The site `phase-fit` Entry 28 records — the
    `.then_some(entry.controller)` inside `targeting_source_controller`'s stack
    `or_else` fallback in `crates/engine/src/game/triggers.rs` (`:800` at this
    base), measured there by the phase-1 executor — is adjudicated: **at
    `targeting_source_controller`** term 6's **meaning obligation holds**, that
    destination's `None` already meaning "no controller for this source", so the
    decision-revision trigger stated with term 6 above does **not** fire **at that
    site**. This leg re-adjudicates no site's term and reopens none; the trigger's
    status elsewhere is settled where that site's disposition is settled — for a
    **`delegated`** site, by the meaning-obligation resolution in term 6's
    `delegated` bullet above. The leg is therefore **not** an *absence* claim.
    What phase 3 owes instead is (a) that for every site the census classifies
    term 6, the **disposition** phase 1 recorded for it — a **closure obligation
    satisfied** in one of the three shapes (terminal, keyed or `local`), or that
    obligation **discharged** by term 6's `delegated` precondition — is the one still
    in force; and for a `local` site that both of its limbs still hold, since a use
    line added to the binding's body after phase 1 is exactly the escape this leg
    must see; and, for a **`delegated`** site, that both of **its** limbs still hold
    — that no direct governed-field read has appeared in the delegating authority's
    body **and that no governed-field value arrives in that body other than through
    the authority its declaration names** (limb (i), **both** of whose conjuncts this
    re-check owes — **charter round 12's repair**, because a body that **substitutes
    its delegate** while keeping its declaration makes no direct read and still names
    a reader-key authority, so a re-check asking only about direct reads would pass
    it; and that is an **un-rechecked limb-(i) failure**, not the record cost the
    mis-naming bound in term 6's `delegated` bullet above covers, which holds only
    while the body is fixed), and that the **named inner authority** is still a
    reader-key
    member whose own closure obligation still holds (limb (ii)) — since a new direct
    read in that body, a governed-field value arriving past the declared authority,
    or the loss of the inner authority's needle, is exactly the
    escape this leg must see for a discharge, and a leg that never named the
    disposition would pass a site carrying it; and (b) that the census's term-6
    classification set
    is still the set phase 1 adjudicated — a set that silently grew is a phase-1
    escape and is reported as one, in the same shape as the 5-P roster leg above.
    If a later phase legitimately takes term 6, this leg covers that site's
    disposition too — its closure obligation in whichever of the three shapes, or its
    discharge and both of that discharge's limbs. **This leg asserts no count, here
    or anywhere**: the set is the census's to report and the leg's job is that it has
    not silently changed.
  - **The write authority (no term, per claim 8's preamble (i)):** the
    planar-handoff behaviour is phase 4's row; what phase 3 adds is that the
    authority refuses or asserts against a write for a controllerless kind, with
    the exhaustive match itself `DEFERRED(phase 4)`.
- **The wire-identity row** (claim 1) plus a controllerless round trip and a fence
  round trip in both shapes.
- **The transposition-hash rows:** two boards differing only in controller presence
  at the same source must not collide, on **both** planner hashes; the existing
  positive leg (differing *seats* still differ) must stay green; and phase 1's
  differential cache-key assertion must still hold for controller-bearing boards,
  which is claim 1's AI-side leg.
- `cargo fmt --all`; full workspace clippy; full nextest run; `pnpm run
  type-check`; `pnpm vitest run` over the stack component directory. Phase 1's
  population census must still be green and still sharp under M1–M3 on each of its
  three keys. `node scripts/check-protocol-version.mjs` must pass **unchanged** —
  the checker pins values and does not observe shapes, so its passing here is not
  evidence of anything about the wire; claim 1's test is.

### Deferrals

- The replay-journal kind↔controller gate and its new error variant, the
  persisted-restore refusal, and the write authority's exhaustive kind match →
  **phase 4**.
- **Bump #1** → **phase 4**; this phase must not touch `PROTOCOL_VERSION`.
- Parent-charter row **3** → **phase 4**.
- `cargo ai-gate` → **3d**, on claims 1 and 7 together **for this run's
  contribution only**: they establish that nothing in 3a-II perturbs a key the
  gate can reach. Whether the parent's §6 premise ("confirm no change. No baseline
  refresh") still holds at the 3d run is **3c's** question, because 3c is the
  phase that first makes a controllerless entry constructible by a production
  path, and §5 records that as a handover.
- The 3b/3c/3d items as listed in phase 1, unchanged, including
  `StackObjectClass` → **not in this run**.

---

## Phase 4 — Close the admission holes, and perform Bump #1

### Goal

Make the kind↔controller agreement an enforced invariant at every boundary where a
stack entry can enter the engine from outside it — the replay journal and the
persisted-state restore — and at the one in-engine write that can change a
controller after construction, which is the write authority phase 1 created. Then
perform the single protocol bump §4's wire-emission matrix assigns to this phase.
Nothing here changes a serialized shape; the shapes landed in phase 3.

### Scope rule

- `crates/engine/src/game/stack.rs` — the resolved-push precondition.
- `crates/engine/src/types/resolved_commands.rs` — one new replay-invariant error
  variant and the push command's precondition comment.
- `crates/engine/src/types/game_state.rs` — the persisted-restore refusal, and the
  exhaustive kind match inside the write authority phase 1 landed
  (`replace_controller`, which is phase 1's output and not pre-existing code).
- `crates/lobby-broker/src/protocol.rs`, `crates/server-core/src/protocol.rs`,
  `client/src/adapter/ws-adapter.ts`, `client/src/network/protocol.ts`,
  `scripts/check-protocol-version.mjs` — the bump. Any of these that turns out to
  re-export rather than hold a literal is dropped from the materialized list by
  claim 1's re-derivation, not carried as a no-op edit.
- `crates/engine/tests/integration/`, `client/src/network/__tests__/`,
  `client/src/adapter/__tests__/` — the invariant rows and the protocol pins.
- **Out of bounds:** any serialized shape (landed in phase 3); any lobby-protocol
  version, lobby floor, draft-protocol version or directory version; any derived
  constant the checker requires to stay an expression; phase 1's narrowing
  vocabulary and every site's classification.

### Claims this phase must establish

1. **The bump's full surface, re-derived from scratch.** The plan must read
   `scripts/check-protocol-version.mjs` **end to end** at its own phase base and
   enumerate every surface the checker pins or refuses — including the pins that
   live in a **test title** and in a **function name**, which a grep for the
   constant does not reach, and the required-before-admitted ordering constraints
   inside a gate block. Every list in this charter's inputs is a prior pass and
   must not be inherited: the version has already drifted by double digits across
   passes. In particular: the minimum-supported constant is **derived** and the
   checker requires that expression — it must not be hardcoded; and the checker
   refuses a bare integer on any other `PROTOCOL`/`MIN_SUPPORTED` constant, so the
   P2P wire constant must move with the game protocol version rather than be left
   behind.
2. **Whether §4's matrix states the correct reason for Bump #1.** The matrix
   justifies it as an emission bump ("every peer receives the changed shape
   immediately"). The measurement is phase 3's **three landed claims read
   together, not claim 1 alone**: claim 1 gives byte-identity for the entries the
   current wire can represent, claim 7 gives that no production peer in this run
   emits any other entry, and claim 2 gives whether an old payload is still
   rejected. If no byte a new peer emits differs and no old payload is rejected,
   this is a **pre-emptive / acceptance-widening** bump, not an emission bump, and
   the changelog line must say so and must cite the file's own existing precedent
   for that class. If claim 7 ever fails to hold, the emission-bump reading the
   matrix states becomes the correct one and no correction is recorded. The plan
   performs the bump as chartered either way and records any correction under the
   design doc's corrections convention; it does **not** silently write the matrix's
   stated reason if its own measurement contradicts it.
3. **That exactly one bump is performed and nothing outside its surface moves.**
   Measurement: the checker's own assertions over the versions that must stay
   fixed.
4. **That the engine already refuses a decoded combat-damage object at the restore
   chokepoint**, so the new refusal is a sibling at the same chokepoint reusing the
   existing error variant rather than a new one. If it does not, the plan says so
   and adjudicates the variant through `/add-engine-variant`.
5. **That the one new replay-invariant error variant passes the
   `/add-engine-variant` gate** — existence, parameterization (it must not be
   collapsed into an existing variant that structurally requires a payload a
   controllerless push cannot supply, which would conflate two distinct invariants
   and break an already-published assertion), and categorical boundary. The gate's
   discoverability step requires `data/engine-inventory.json`, which is gitignored:
   the plan runs `cargo engine-inventory` once (under the cargo lock) before
   proposing it.
6. **That the new precondition is not ordered ahead of the pre-existing ones**, so
   an existing invariant failure still reports as itself.
7. **That the write authority's exhaustive kind match discharges the writer key's
   obligation** — the authority refuses a write for a kind whose existence warrant
   forbids a controller, and the writer key's single admissible classification now
   has its enforcement rather than only its assertion. CR 901.10b is the authority
   for the write that is permitted; CR 112.2 with CR 113.8 and CR 603.7d–g is the
   warrant for which kinds a controller may be written to.

### Verification plan — row 3 lands here

- **Parent-charter row 3: journal replay accepts a controllerless push and still
  rejects an unseated `Some(..)`.** Four legs, each separately sharp: a
  controllerless combat-damage push is accepted; a controllerless spell or ability
  push is refused; a seated-but-unknown controller is still refused by the
  pre-existing invariant, unchanged; and a combat-damage push that *carries* a
  controller is refused by the symmetric half. Sharpness: deleting the kind match
  in the absent arm reds the second leg; deleting the seating check reds the third.
  Sibling negative: the same command replayed at a wrong stack depth must still
  report the depth invariant, proving the new precondition did not jump the queue.
- **The persisted-restore row:** a **raw serialized payload with the controller key
  deleted** on a spell entry is refused *by the chokepoint's own refusal and not by
  the deserializer* — the row asserts the specific restore-error variant, not
  merely an `Err`, with a paired leg showing that same payload **decodes
  successfully** into a state, so the gate rather than serde is what refused.
  Sharpness: deleting the new arm reds it. If phase 3's claim 2 measures that the
  key stayed **required**, this row's subject does not exist: phase 4 records that
  and discharges the restore-gate deferral as **not-applicable** rather than
  letting it be silently satisfied by serde with zero phase-4 code. An ordinary
  state still loads; the chained resolving-entry position is covered too. The
  fixture must be a raw payload, not a Rust-built state — the hole is a
  deserialization hole and only a forged payload reaches it.
- **The planar-handoff row (CR 901.10b), which is also claim 7's behavioural
  half:** the handoff does not give a controllerless object a controller, with the
  phenomenon's own ability entry on the same board **receiving** the new
  controller as the reach-guard, so the no-op cannot pass on a handoff that did
  nothing. Sharpness: delete the kind arm that refuses the controllerless write and
  the row reds.
- **The bump rows:** the checker script, the value-pin assertions, the renamed
  version-bearing test function, and the two client title/numeral pins — each of
  which reds if any one surface is left at the superseded numeral. Negative: the
  versions that must not move are asserted unchanged, so an over-broad bump reds
  too.
- Phase 1's population census must still be green and still sharp under M1–M3 on
  each of its three keys; this phase adds reads at the new gates and enforcement
  inside the write authority, so each must be classified like any other member
  rather than exempted for being new.
- `cargo fmt --all`; full workspace clippy; full nextest run;
  `node scripts/check-protocol-version.mjs`; `pnpm run type-check`;
  `pnpm vitest run` over the network and adapter protocol tests.

### Deferrals

Nothing within Phase 3a-II remains after this phase. Deferred beyond it, unchanged
in attribution: pushing any `CombatDamage` object, `PendingCombatLifelink.origin`,
and the manabrew unsupported-capability registry entry (with its array-length
bump) → **3c**; `DamageSourceRef`, `damage_source_view`, `LKISnapshot.is_commander`
and `is_token` → **3b**; Bumps #2 and #3 → **3b**/**3c**; the combat-damage-timing
policy module, the gate flip, the `IMPLEMENTED_LEGACY_AXES` registration and the
preset wiring → **3d**; `cargo ai-gate` → **3d** per the parent charter §6; phase
1's claim 7 and phase 3's claims 1 and 7 discharge **3a-II's** contribution to the
parent's no-change premise and nothing beyond it, with the 3c handover recorded in
§5. Folding the controller into `StackObjectClass` → **not in this run** (D9(b));
claim 4 of phase 1 establishes it stays a small edit if a later axis wants it; any
teams-aware change to the opponent semantics of the relation sites → out of scope
for this axis.

---

## 5. Seam notes

**Shared files across phases.** Per-phase scopes overlap, which sequential
execution makes safe; no global partition is required. The overlaps to expect:

- `crates/engine/src/types/game_state.rs` is in **all four** phases (API,
  vocabulary and the in-module routing → privacy → type and shape → invariants).
  It is the single highest-collision file in the run; each phase's reviewer should
  read it against that phase's goal only. It is also the file the
  defining-module census key exists for, precisely because it is in all four
  scopes and privacy never binds it.
- `crates/engine/src/game/stack.rs` is in phases **1, 2 and 4** — in phase 1 for
  the live-controller accessor, its in-file readers **and** the resolving-spell
  snapshot authority that carries phase 1's term-5 decision.
- `crates/engine/tests/integration/main.rs` (the `mod` list) is a shared
  registration file in phases **1, 3 and 4**, and is in the standing inclusion
  class — an executor that meets it outside its materialized list stops and
  returns it as an admitted-class addition rather than editing it.
- `crates/engine/src/game/derived_views.rs` is in phases **1** (the projection's
  reader body *and* the second live-controller authority) and **3** (the field and
  the projection's shape).
- `crates/engine/src/game/elimination.rs` is in phase **1** (the stack sweep's
  comparison **and** the `active_spell_resolution` teardown that consumes the
  propagated caster). Both are phase-1 reads; phase 3 accepts both behaviourally
  through row 1 and its resolution-frame leg.
- `crates/engine/src/game/engine.rs` is in phase **1** only, and holds the
  exclusion-shaped predicates term 1b governs — the CR 117.3d auto-pass decision
  and the announcement-proposer predicate. Phase 3 accepts them behaviourally
  through the term-1b leg, which is a dependency-seam acceptance of the same shape
  as row 1's.
- `crates/engine/src/game/planechase.rs` is in phase **1** (the write routed
  through the authority) and the authority's enforcement is in phase **4**. The
  write's behaviour is phase 4's planar-handoff row.
- `crates/phase-ai/src/planner/mod.rs` is in phases **1** and **3**, and holds the
  planner's controller folds — on the measurement this charter inherited as
  rationale, a direct fold and a whole-entry JSON fold, which phase 1's claim 7
  re-measures rather than assumes. Both are cache keys; a change to either is a
  search-behaviour change, and the gate that would detect one is deferred to 3d.
  Phase 1 owns their value identity (claim 7), phase 3 owns their shape-driven
  identity (claim 1).
- The phase-1 population census module is landed in phase **1** and
  **re-verified sharp in phases 2, 3 and 4, on each of its three keys** rather
  than merely re-run green. It is the one artifact in the run whose job is to red
  on work nobody planned, so a phase that only observes it green has not checked
  it.
- `client/src/adapter/types.ts` is in phase **3** only;
  `client/src/adapter/ws-adapter.ts` in phase **4** only — a deliberate separation
  so the TS mirror of a shape and the TS mirror of a version number are reviewed
  against different claims.

**Surfaces held green via strict-failure tags: none.** No Oracle text is newly
accepted or newly deferred anywhere in this run, so `data/coverage-report.json`
does not move, no `Effect::unimplemented` marker is added or removed, and no
strict-failure tag is required or permitted. A phase plan that proposes one is
proposing out-of-scope work.

**Parser surface: none.** No file under `crates/engine/src/parser/` is in any
phase's scope. The nom mandate is satisfied vacuously; no
`contains()`/`starts_with()`/`find()` parsing dispatch appears anywhere in this
run. Note that the phase-1 census is **not** a parser and is not subject to the
mandate: it reads Rust source text, routing through the repo's single authority on
which part of a line is code, which is the pattern that module exists to enforce.

**New API this run creates, recorded here so no later phase mistakes it for
existing code.** The by-default accessor family, the live-controller authorities'
widened signatures, the `PlayerId` constructor (phase 2), the combat-damage
constructor (phase 3) and **the single write authority (`replace_controller`)** are
all produced by this run. The write authority is called out because this charter
names it in two phases' text, and a planner reading those as references to existing
code would conclude the charter was stale.

**Charter-scope additions to record upstream.** Three surfaces inside this run are
forced or required by the type change but are **not** named in the parent
charter's §9 Phase 3a-II scope list. They are inside 3a-II's bounds, and the run
must record them as additions in the merged design doc's corrections convention
rather than letting them read as scope creep — but on two different bases, which
the record must keep distinct: the **resolution fence's captured controller**
(phase 3) and the **`crates/phase-llm` seat-label consumer** (phase 1 reader,
phase 3 `None` representation — a crate the parent's §3.6 reader enumeration does
not name, and which the committed probe doc's downstream split also misses) are
**compiler-forced** by this run's own type change; the **persisted-restore
admission gate** (phase 4) is **not** — it is new *enforcement* whose necessity is
contingent on phase 3's claim 2, no compiler error produces it, and it is recorded
as an addition on that basis.

Two further records are of a different kind and belong here too, because both are
rules decisions this charter makes that the parent does not: the **propagated-
caster narrowing** (phase 1's term-5 decision at the resolving-spell snapshot
authorities) changes no declaration and extends no scope; and the **single write
authority with a kind-warranted exhaustive match** (phase 1's creation, phase 4's
enforcement) replaces a direct field write at the CR 901.10b handoff with an API
whose obligation is a rule. Phase 4's plan also carries the §4-matrix reason
correction (its claim 2) and phase 1's live-controller-authority caller-count and
set-cardinality corrections (its claim 2).

**Two handovers rather than additions, both to 3c, which is the phase that first
pushes a `CombatDamage` object from a production path.**

1. **The `cargo ai-gate` premise.** Phase 3's claim 7 bounds this run's
   contribution to the parent §6 premise. 3c inherits the question of whether
   "confirm no change. No baseline refresh" is still the right instruction at 3d.
   Nothing in 3a-II can answer it, and no claim in this charter should be read as
   having answered it.
2. **The term-5 `5-P` roster — a hard gate on 3c, not an inherited question.**
   Every site phase 1 classifies **5-P** asserts a controller present on a
   warrant that is **this run's phase order**: no production path pushes a
   controllerless object until 3c. **3c is the phase that destroys that
   precondition**, so 3c must revisit every site on the roster **before it lands**
   and, per site, **re-warrant** it (a 5-K warrant now holds, or 3c's routing
   proves the site unreachable for a controllerless object), **widen** it (the
   parameter or its propagation destination becomes `Option`-shaped — the route
   phase 1 was forbidden to take, because it reaches a `WaitingFor` declaration
   that phase 1's out-of-bounds list defers and that no phase in 3a-II claims),
   or **refuse** it (the site is a defect and 3c repairs the caller). The roster
   is declared in the source by phase 1's census with its
   measured cardinality, and each site's assertion message names the warrant and
   3c, so 3c's planner finds the obligation in the code and not only here.
   **Landing 3c with a non-empty, unrevisited roster is a defect in 3c.** Term 5's
   `5-P` definition is the authority on what the class does and does not license;
   this entry exists so 3c meets it where it looks for inherited questions.

---

## 6. Recursive phase-fit check

Counting rule, applied uniformly: T1 fires at **≥2 units**, where one unit is one
coherent mechanic implementable by a single skill-checklist pass *regardless of how
many lockstep layers it touches*; T2 fires at **≥13 scope paths**, with test
fixtures and regenerated pipeline data excluded outright, committed generated
artifacts and translation mirrors grouped with their authored source, and directory
entries expanded before grouping. **Only the conjunction fires.** No run in this
charter carries a committed generated artifact or an i18n mirror (phase 3's claim 4
keeps it that way), so no grouping reduces any count.

| Phase | T1 (units) | T2 (production paths) | Conjunction |
|---|---|---|---|
| **1** — route reads | **1** | ≥17 — **fires** | **fails** (T1) |
| **2** — privatize | **1** | **~84** (55 integration-test files excluded by the rule) — **fires** | **fails** (T1) |
| **3** — widen | 3–5 — **fires** | **8** — fails | **fails** (T2) |
| **4** — invariants + bump | 4 — **fires** | **8** — fails | **fails** (T2) |

**Round 5 moves no figure, and says why per repair rather than asserting it.**
Round 2's review re-derived all four figures independently and exactly; rounds 3
and 4 re-derived them again and **concurred**, round 4 re-arguing the conjunction
against each of that round's repairs site by site. This round's two repairs are a
goal's reach, one new claim, two extended claims, one replaced assertion and the
ledger — and each is count-neutral for a stated reason:

- **F1's in-module construction population** — the work lands in **phase 2**,
  whose scope rule already lists `crates/engine/src/` and therefore the type's
  declaring file; the literals sit inside that one production path and its inline
  `#[cfg(test)]` modules, which are neither separate paths nor test *files*, so
  phase 2's T2 figure is untouched. Its T1 stays at **one**: the same
  `StackEntry { .. }` → `StackEntry::new(..)` substitution applied to sites the
  earlier goal left out is the same mechanic, and claim 7's instrument is phase
  1's existing pass-2 rename or a second key of a census phase 1 already owns — no
  new pipeline. **Phase 1 gains no content**: claim 1 already *produced* the
  construction half of pass 2's error list, and the repair only forbids discarding
  it. **Phase 3 gains no population**, and
  `crates/engine/src/types/game_state.rs` was already the first entry of its scope
  rule. No unit and no path on any of the three phases.
- **F2's replacement sentence and claim 6's measurement** — one code-state
  assertion becomes one claim, in a file
  (`crates/engine/src/types/game_state_size.rs`) that stays in phase 3's scope
  rule either way, since claim 6 must read it to establish that the ceiling holds.
  The measurement is a `rustc` flag on a build this phase already runs, and the
  possible table edit is the same comment-only, standing-class edit the scope rule
  already contemplated. No unit, no path; phase 3's T2 figure of **8** is
  unchanged.

So the table stands as rounds 2, 3 and 4 derived it. Round 4's own per-repair
count-neutrality arguments — for its two census keys, term 1b, the writer key and
the packaging split — were re-argued and confirmed by that round's review and are
not restated here.

**Round 6 moves one cell and no verdict, and the cause is the base, not a
repair.** The rebase to `85a8d7ee5` grew the population: phase 3's T2 is **11**,
not the **8** the table's phase-3 row derived at `f74b069c0`, because the term-3
destination class gained a seventh member (the round-6 base-movement record names
it). **The conjunction is unchanged — 11 is still below the ≥13 threshold, so
phase 3 still fails on T2** — and the row is left as rounds 2–4 derived it rather
than overwritten, because it is their derivation and the correction's cause is
disjoint from theirs: the F1 and F2 count-neutrality arguments above remain true
as stated, since neither repair added a path. **Phase 1's cell needs no
correction** — it is written as a floor (`≥17`) and its exact cardinality was
always claim 1's two-pass compiler measurement, which returned **45** production
paths at the new base. Round 6 re-derives no other cell, and a later phase must
not read this note as licence to re-partition: the cause of the movement is a base
change, which this charter's design was built to survive, and both affected
verdicts are insensitive to it.

**Where the figures come from, and why the verdict is insensitive to the one
residual.** Phase 2's figure is the file count of production construction sites
across the six construction crates (`crates/engine/src` the large majority, with
single-file contributions from `engine-wasm`, `server-core`, `manabrew-compat` and
`phase-server`); the 55 integration-test files the same scan returns are excluded
outright by the rule, and round 1's "~140" was the *unexcluded* total — the
correction moved the figure, not the verdict. Phase 1's figure is a **floor**, not
an estimate: its exact cardinality is claim 1's two-pass compiler measurement and
no number here is inherited by the plan, but the engine lib's reader files alone
already exceed 13 under every scan, and round 1's "~35–40" was partly derived from
two crates that hold constructions and no readers at all. T2 fires under every
value in the bracket, so the conjunction verdict does not depend on the residual.
Phases 3 and 4 are counted from their own scope rules, with directory entries
expanded and test directories excluded: phase 3 is the type's file, the
size-ceiling file, the derived-views file, three out-of-engine consumer files and
two client files — **eight**; phase 4 is three engine files plus the five bump
surfaces the checker pins — **eight**. Both fail T2 with a five-path margin, not on
a tie, and each has headroom to thirteen for any standing-class extension the
orchestrator admits at scope-freeze. Each extension re-counts T2 over the extended
list and re-evaluates the full conjunction; **T2 alone never triggers a split.**

**Phase 1's unit count, argued rather than asserted, and re-argued against this
round's repairs.** Its content is the by-default reader API, the single write
authority, the in-module routing, the live-controller authorities' widening with
their callers, the read rewrites, the narrowing vocabulary and every member's
classification, the three-key population census and the cache-key differential
assertion. These are not independent mechanics: they cannot change shape
independently *if* the live authorities' fallback arm is the by-default read,
which phase 1's plan confirms at its base (claim 2's compiler enumeration also
establishes it); that is a lockstep relationship, which the unit definition
instructs us to count as one. The lockstep set is **three-way** — the by-default
accessor, `stack_object_controller`, and `derived_views`' narrower
announcement-window authority, which shares the same fallback arm and is already
in both phase 1's and phase 3's scope — which *strengthens* the one-unit reading
rather than weakening it. The read rewrites are that mechanic's call sites; the
**vocabulary is that mechanic's API surface**, not a second mechanic — it is the
set of narrowings the accessor's return type admits, and it cannot exist apart
from the accessor; the census and the cache-key assertion are that mechanic's
discriminating tests; and the write authority is the same encapsulation mechanic's
other half, which is why its name and its body land here and only its *kind
enforcement* lands in phase 4. **One unit.**

This round's repairs do not disturb it. The two added census keys are keys of the
same instrument, which T1 never counts. Term 1b is a **parameterization of an
existing term**, not a new one — which is the point of taking the
parameterizing repair rather than the narrower one: a sibling term would have
been a second thing to specify, while a polarity parameter is one term with two
obligations. Term 6's second obligation is an admissibility condition on a term
that no site in this run carries. And F4's repair *removes* a specification
burden rather than adding one: the write leaves the question vocabulary entirely
and is governed by a key and a kind match that were already chartered. **Round 5's
repairs do not disturb it either**, and in phase 1's case do not touch it: the
construction half of claim 1's pass-2 error list is an output this phase's
existing measurement already produces, and reporting rather than discarding it is
not a mechanic.

This phase remains the documented **degenerate edge** the conjunction exists to
protect: size without split structure. Its correct remedy is a single large phase
whose diff is small in *judgement* even where it is wide in *paths* — which is
precisely what moving the construction sweep out to phase 2 achieves.

**Phase 2's unit count.** One substitution, mechanically checkable, introducing no
expression that was not already present. One unit. Also the degenerate edge, and
splitting it further by crate would multiply pipelines without multiplying signal
(see `phase-charter-rationale` §R0).

**No second-level firing is expected.** If one occurs inside a phase before its
executor dispatch, the route is a charter revision splitting that phase; if it
occurs with landed candidates, the route is an expansion case, not a restart.

---

## 7. Attribution of the parent charter's three required test rows

| Parent row | Lands in | Where its code lives | Why not earlier |
|---|---|---|---|
| **1.** CR 800.4a: a controllerless entry survives a player leaving, with that player's own triggered ability removed as the same-board control | **Phase 3** | **Phase 1** (the sweep's comparison widens with the live-controller authorities; the resolution-frame leg's code is phase 1's term-5 narrowing) | No controllerless object is constructible before phase 3. Phase 1 carries this row as `DEFERRED(phase 3)`; phase 3 is its acceptance. |
| **2.** No seat attributed to a controllerless entry in `DerivedViews` | **Phase 3** | **Phase 3** | Same — and the display field's own widening is in phase 3. |
| **3.** Journal replay accepts a controllerless push and still rejects an unseated `Some(..)` | **Phase 4** | **Phase 4** | The gate it proves is phase 4's; it additionally needs a controllerless object, which phase 3 supplies. |

Every row pairs an accepted/Modern control on the same board and is proven sharp
by mutating the fix — stated per row in each phase's verification plan above.
Row 1's sharpness mutation is specifically the **negative** rewriting of the
sweep's affirmative comparison, not the removal of the comparison, because the
affirmative form is what CR 800.4a requires the sweep to keep; and row 1 carries a
**second** sharpness mutation on its resolution-frame leg — substituting the
flattening repair for phase 1's term-5 assertion — because the two legs fail under
different mutations and a single mutation would have left one unproven. The two
rows that rest on code landed in an earlier phase are explicitly marked as
acceptance of a dependency seam, which is the structure the charter contract
names.

The vocabulary's own legs in phase 3 are **not** parent-charter rows and do not
substitute for them; the one added this round (term 1b's CR 117.3d leg) is a
phase-3 acceptance of a phase-1 seam in the same shape as row 1, and is listed in
phase 3's verification plan rather than here.

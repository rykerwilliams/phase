//! CR733 P2 coverage for objects landing on the stack.
//!
//! Two authorities feed one command. `stack::push_to_stack` is CR 405.1 /
//! CR 601.2a; `stack::push_copy_to_stack` is CR 707.10. They are journaled as a
//! single `ResolvedStackPushCommand` parameterized by `ResolvedStackPushOrigin`
//! rather than as two siblings, because both journal *after* every
//! source-referential stamp has been written into the entry — so both record the
//! same operand set (the finished entry plus its CR 405.2 position) and differ
//! only in which rule to cite.
//!
//! The load-bearing fixture is Auriok Siege Sled, whose activated ability is
//! `Effect::ForceBlock { attacker: Some(Source) }`. That is the one input shape
//! that reaches `bind_force_block_source_recursive`, so it is the only fixture
//! that can tell "journal after stamping" apart from "journal before stamping".
//! A plain spell is degenerate here: with no back face on the source and no
//! force-block referent to bind, the authority stamps nothing and the journal
//! point is unobservable. Do not replace it with a simpler card.
//!
//! Every replay below applies a recorded push to a prefix containing no stack
//! POP, and the `StackDepthMismatch` assertions here are about a push applied
//! TWICE — a push is not idempotent — not about crossing a removal.
//!
//! The CR 405.2 top-of-stack pop IS journaled now
//! (`cr733_resolved_stack_pop.rs`), so a replay may cross one by applying the
//! recorded pop first; `a_recorded_pop_unblocks_a_later_push_replay` in that
//! file demonstrates exactly that against a predecessor where the push alone
//! still fails. Removals that remain un-journaled (remove-at-index and
//! retain-by-predicate, CR 701.6a and the CR 800.4a elimination sweep) still
//! make a crossing replay fail closed by design — the fix there is to journal
//! them, never to relax this applier's precondition.

use engine::game::game_object::ObjectIncarnationRefExt;
use engine::game::scenario::{GameRunner, GameScenario, P0};
use engine::game::stack::{apply_resolved_stack_entry_finalize, apply_resolved_stack_push};
use engine::types::ability::TargetRef;
use engine::types::actions::GameAction;
use engine::types::card_type::CoreType;
use engine::types::game_state::{
    CastPaymentMode, CombatDamageSubStep, GameState, StackEntry, StackEntryKind, StackObjectClass,
    WaitingFor,
};
use engine::types::identifiers::{ObjectId, ObjectIncarnationRef};
use engine::types::mana::{ManaColor, ManaCost};
use engine::types::phase::Phase;
use engine::types::player::PlayerId;
use engine::types::resolved_commands::{
    ResolvedRulesCommand, ResolvedStackEntryFinalizeReplayInvariantError, ResolvedStackPushCommand,
    ResolvedStackPushOrigin, ResolvedStackPushReplayInvariantError,
};

// Verbatim Oracle text (Scryfall, 2026-07-25). The first ability is the one
// under test; "this creature" is the self-reference the force-block parser
// lowers to `ForceBlockAttackerRef::Source`.
const AURIOK_SIEGE_SLED: &str = "{1}: Target artifact creature blocks this creature this turn if \
                                 able.\n{1}: Target artifact creature can't block this creature \
                                 this turn.";

// Real Twincast (M19 etc.), verbatim.
const TWINCAST: &str = "Copy target instant or sorcery spell. You may choose new targets for the \
                        copy.";

// A no-target sorcery so the copy pipeline never has to retarget anything.
const ELVISH_TOKEN_SPELL: &str = "Create a 1/1 green Elf Warrior creature token.";

/// Every stack-push command journaled after `from`, in journal order.
fn stack_pushes(state: &GameState, from: usize) -> Vec<ResolvedStackPushCommand> {
    state
        .resolved_rules_journal
        .entries()
        .iter()
        .skip(from)
        .filter_map(|entry| entry.command.clone())
        .filter_map(|command| match command {
            ResolvedRulesCommand::StackPush(command) => Some(*command),
            _ => None,
        })
        .collect()
}

fn make_artifact_creature(runner: &mut GameRunner, id: ObjectId) {
    let object = runner.state_mut().objects.get_mut(&id).unwrap();
    object.card_types.core_types = vec![CoreType::Artifact, CoreType::Creature];
    object.base_card_types = object.card_types.clone();
}

/// CR 405.1 + CR 601.2a: a real cast journals one exact `Put` push whose
/// recorded entry is the entry that landed, at the CR 405.2 position it landed
/// at, and replaying that record installs it without re-deriving anything.
#[test]
fn real_cast_journals_an_exact_put_stack_push() {
    let mut scenario = GameScenario::new();
    scenario.at_phase(Phase::PreCombatMain);
    let spell = scenario
        .add_spell_to_hand_from_oracle(P0, "Raise the Alarm", true, ELVISH_TOKEN_SPELL)
        .with_mana_cost(ManaCost::zero())
        .id();

    let mut runner = scenario.build();
    let pre_state = runner.state().clone();
    let journal_start = pre_state.resolved_rules_journal.entries().len();
    assert!(
        pre_state.stack.is_empty(),
        "reach-guard: the stack is empty, so the push lands at CR 405.2 position 0"
    );

    let card_id = runner.state().objects[&spell].card_id;
    runner
        .act(GameAction::CastSpell {
            object_id: spell,
            card_id,
            targets: vec![],
            payment_mode: CastPaymentMode::Auto,
        })
        .expect("the real cast must put the spell on the stack");

    // CR 405.1 reach guard: the spell genuinely landed on the stack, so the
    // journal assertion below cannot pass vacuously.
    let landed = runner
        .state()
        .stack
        .iter()
        .find(|entry| entry.id == spell)
        .expect("CR 405.1: the cast spell is on the stack")
        .clone();

    let pushes = stack_pushes(runner.state(), journal_start);
    let recorded: Vec<_> = pushes
        .iter()
        .filter(|push| push.entry.id == spell)
        .collect();
    assert_eq!(
        recorded.len(),
        1,
        "the stack authority must journal exactly one push for the cast spell"
    );
    let push = recorded[0];
    assert_eq!(
        push.origin,
        ResolvedStackPushOrigin::Put,
        "CR 405.1 / CR 601.2a: a cast spell is a Put, not a Copy"
    );
    assert_eq!(push.entry.id, spell);
    assert_eq!(push.entry.source_id, landed.source_id);
    // CR 112.2: "A spell's controller is, by default, the player who put it on
    // the stack. Every spell has a controller." Both sides read the snapshotted
    // by-default fact through the accessor, so the equality is `Option`-vs-
    // `Option`; the presence assertion is what keeps `None == None` from
    // satisfying it, now that an absent controller is representable.
    let landed_controller = landed.by_default_controller();
    assert!(
        landed_controller.is_some(),
        "CR 112.2: the landed spell has a by-default controller"
    );
    assert_eq!(push.entry.by_default_controller(), landed_controller);

    // A cast is two-phase, and this family covers only the first phase.
    // `announce_spell_on_stack` pushes at CR 601.2a with `ability: None` and
    // `actual_mana_spent: 0`; the finalized ability and mana are retagged onto
    // the SAME entry later at CR 601.2i (`casting_costs.rs`, "Update the
    // existing stack entry (pushed at announcement)"). So the record is the
    // announcement snapshot, and the live entry has since moved on. Asserting
    // both halves pins the seam instead of letting a future reader assume the
    // record is the finalized spell.
    assert!(
        matches!(
            push.entry.kind,
            StackEntryKind::Spell {
                ability: None,
                actual_mana_spent: 0,
                ..
            }
        ),
        "CR 601.2a: the recorded push is the announcement entry, got {:?}",
        push.entry.kind
    );
    assert!(
        matches!(
            landed.kind,
            StackEntryKind::Spell {
                ability: Some(_),
                ..
            }
        ),
        "CR 601.2i: the live entry was retagged with its finalized ability by a \
         seam this family does not cover, so the record above is genuinely the \
         earlier CR 601.2a snapshot rather than a copy of the live entry"
    );

    // CR 405.2: the recorded index is the pre-push depth, which is where the
    // entry ends up. Recording the post-push depth would make this 1.
    assert_eq!(
        push.resulting_position, 0,
        "CR 405.2: the push onto an empty stack occupies index 0"
    );

    // Replay-exactness: the recorded push installs the entry verbatim against
    // the captured predecessor state, with no restamp and no rescan.
    let mut replay = pre_state;
    apply_resolved_stack_push(&mut replay, push)
        .expect("the recorded push must replay against its captured predecessor");
    assert_eq!(
        replay.stack.len(),
        1,
        "replay installs exactly one stack entry"
    );
    assert_eq!(
        replay.stack[push.resulting_position], *push.entry,
        "CR 405.2: replay installs the recorded entry, verbatim, at the recorded index"
    );
    // The push family covers the push only. The Hand → Stack move is the
    // zone-change family's record, so this applier must not have moved the card.
    assert_eq!(
        replay.objects[&spell].zone,
        engine::types::zones::Zone::Hand,
        "the stack-push applier installs the entry and nothing else"
    );

    // Fail-closed: re-applying finds the stack one deeper than recorded.
    assert!(
        matches!(
            apply_resolved_stack_push(&mut replay, push),
            Err(ResolvedStackPushReplayInvariantError::StackDepthMismatch {
                expected: 0,
                found: 1
            })
        ),
        "a stack push is not idempotent: a second application must fail closed"
    );

    // Fail-closed: even at the right depth, the same entry id cannot land twice.
    let mut duplicate = push.clone();
    duplicate.resulting_position = 1;
    assert!(
        matches!(
            apply_resolved_stack_push(&mut replay, &duplicate),
            Err(ResolvedStackPushReplayInvariantError::DuplicateStackEntry(id)) if id == spell
        ),
        "the applier must refuse to duplicate a live stack entry"
    );

    // Fail-closed: the recorded controller must still be in the game.
    let mut stranger = push.clone();
    // Routed through the single write authority. This fixture seats a stranger
    // and is NOT a CR 901.10b planar handoff; the entry is a spell, so the
    // authority's own kind match admits the write.
    stranger.entry.replace_controller(PlayerId(99));
    let mut fresh = runner.state().clone();
    fresh.stack.clear();
    let refusal = apply_resolved_stack_push(&mut fresh, &stranger);
    assert!(
        matches!(
            &refusal,
            Err(ResolvedStackPushReplayInvariantError::UnknownController(p))
                if *p == Some(PlayerId(99))
        ),
        "the applier must refuse a controller that is not a player in this game"
    );
    // V-RC, rendered leg: the OPERATOR-FACING refusal text, not just the
    // variant. `UnknownController`'s payload widened to `Option<PlayerId>` in
    // phase 3-i, and its `#[error("… {0:?}")]` template renders the payload's
    // `Debug`, so the widening moved this string. Pinned here so a change to
    // either the template or the payload's render reds this test. The legs
    // after it are parent-charter row 3's: a controllerless combat-damage push is
    // admitted, and a push whose controller's presence disagrees with its kind
    // is refused as `KindControllerMismatch`.
    assert_eq!(
        refusal.unwrap_err().to_string(),
        "stack-push command references an unknown controller Some(PlayerId(99))",
        "the replay refusal's rendered text is operator-facing and pinned"
    );

    // `entry` decoded from its own wire form with its controller key set to
    // `controller`. No constructor builds a spell with no controller and the
    // write authority writes only a seat, so decoding is the only way to get that
    // leg's entry; a combat-damage entry with a seat could also come from
    // `StackEntry::new`, which takes any kind, but both legs decode so each push
    // differs from its source entry in the controller key alone.
    let with_controller = |entry: &StackEntry, controller: serde_json::Value| -> StackEntry {
        let mut wire = serde_json::to_value(entry).expect("the entry serializes");
        wire.as_object_mut()
            .expect("an entry serializes as a JSON object")
            .insert("controller".to_string(), controller);
        serde_json::from_value(wire).expect("the edited entry decodes")
    };

    // Row 3, leg 1: a controllerless combat-damage push is ADMITTED. The same
    // push, its entry rebuilt at the same id and source by the constructor that
    // writes no controller, on a fresh state with the stack cleared. CR 112.2 and
    // CR 113.8 give a controller only to a spell or an ability; combat damage is
    // neither.
    let mut absent = push.clone();
    *absent.entry = StackEntry::combat_damage(
        push.entry.id,
        push.entry.source_id,
        CombatDamageSubStep::Regular,
        Vec::new(),
    );
    let mut fresh = runner.state().clone();
    fresh.stack.clear();
    apply_resolved_stack_push(&mut fresh, &absent)
        .expect("row 3: a controllerless combat-damage push is admitted");
    assert_eq!(
        fresh.stack.len(),
        1,
        "reach guard: the admitted push installed one entry"
    );
    assert_eq!(
        fresh.stack[0], *absent.entry,
        "the admitted entry is installed verbatim, still with no controller"
    );

    // Row 3, finalize leg (review round 4's F1). A replayed CR 601.2i finalize
    // cannot retag that admitted entry as a spell, which would leave a spell with
    // no controller on the stack that the push gate never checked. Paired
    // positive first: the real cast's own journaled finalize replays on its own
    // predecessor, so the class check admits a spell's ordinary retag.
    let finalizes: Vec<_> = runner
        .state()
        .resolved_rules_journal
        .entries()
        .iter()
        .skip(journal_start)
        .filter_map(|entry| match entry.command.as_ref() {
            Some(ResolvedRulesCommand::StackEntryFinalize(command)) if command.object == spell => {
                Some(command.as_ref().clone())
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        finalizes.len(),
        1,
        "reach guard: the real cast journals one finalize for the spell"
    );
    let finalize = &finalizes[0];
    let mut predecessor = runner.state().clone();
    predecessor
        .stack
        .get_mut(finalize.entry_position)
        .expect("reach guard: the finalized entry is live at its recorded position")
        .kind = finalize.expected_old_kind.as_ref().clone();
    match finalize.expected_old_paid_facts.as_deref() {
        Some(previous) => {
            predecessor.stack_paid_facts.insert(spell, previous.clone());
        }
        None => {
            predecessor.stack_paid_facts.remove(&spell);
        }
    }
    predecessor
        .objects
        .get_mut(&spell)
        .expect("the spell object is live")
        .cast_occurrence = finalize.expected_old_cast_occurrence;
    apply_resolved_stack_entry_finalize(&mut predecessor, finalize)
        .expect("the real finalize replays on its own predecessor");
    assert_eq!(
        predecessor.stack[finalize.entry_position].kind, *finalize.resulting_kind,
        "the real finalize installs its recorded spell"
    );

    // The forged finalize: every predecessor fact is the admitted entry's, and the
    // result is the real cast's finalized spell, with no cast occurrence to check.
    let mut retag = finalize.clone();
    retag.entry_position = 0;
    *retag.expected_old_kind = absent.entry.kind.clone();
    retag.expected_old_paid_facts = fresh.stack_paid_facts.get(&spell).cloned().map(Box::new);
    retag.expected_old_cast_occurrence = fresh.objects[&spell].cast_occurrence;
    retag.resulting_cast_occurrence = None;
    assert_eq!(
        apply_resolved_stack_entry_finalize(&mut fresh, &retag),
        Err(
            ResolvedStackEntryFinalizeReplayInvariantError::ClassChange {
                position: 0,
                from: StackObjectClass::CombatDamage,
                to: StackObjectClass::Spell,
            }
        ),
        "a replayed finalize cannot change the entry's class"
    );
    assert_eq!(
        fresh.stack[0], *absent.entry,
        "a refused finalize leaves the controllerless combat-damage entry as it was"
    );

    // Row 3, leg 2: a controllerless SPELL push is refused, by the kind agreement.
    let mut controllerless_spell = push.clone();
    *controllerless_spell.entry = with_controller(push.entry.as_ref(), serde_json::Value::Null);
    let mut fresh = runner.state().clone();
    fresh.stack.clear();
    let refusal = apply_resolved_stack_push(&mut fresh, &controllerless_spell);
    assert_eq!(
        refusal,
        Err(
            ResolvedStackPushReplayInvariantError::KindControllerMismatch {
                class: StackObjectClass::Spell,
                controller: None,
            }
        ),
        "row 3: a spell push with no controller is refused"
    );
    assert_eq!(
        refusal.unwrap_err().to_string(),
        "stack-push command's Spell entry has controller None, which its kind does not admit",
        "the kind refusal's rendered text is operator-facing and pinned"
    );
    assert!(fresh.stack.is_empty(), "a refused push installs nothing");

    // Leg 2, omitted shape: the same spell push with its controller key removed.
    let mut omitted_spell = push.clone();
    *omitted_spell.entry = {
        let mut wire = serde_json::to_value(push.entry.as_ref()).expect("the entry serializes");
        wire.as_object_mut()
            .expect("an entry serializes as a JSON object")
            .remove("controller")
            .expect("reach guard: the entry carried a controller key");
        serde_json::from_value(wire).expect("the edited entry decodes")
    };
    let mut fresh = runner.state().clone();
    fresh.stack.clear();
    assert_eq!(
        apply_resolved_stack_push(&mut fresh, &omitted_spell),
        Err(
            ResolvedStackPushReplayInvariantError::KindControllerMismatch {
                class: StackObjectClass::Spell,
                controller: None,
            }
        ),
        "row 3: a spell push whose controller key is omitted is refused"
    );

    // Sibling negative: that same command at a wrong depth still reports the
    // depth invariant, so the kind agreement is not checked ahead of it.
    let mut misplaced = controllerless_spell.clone();
    misplaced.resulting_position = 1;
    assert_eq!(
        apply_resolved_stack_push(&mut fresh, &misplaced),
        Err(ResolvedStackPushReplayInvariantError::StackDepthMismatch {
            expected: 1,
            found: 0,
        }),
        "the depth invariant still reports as itself"
    );

    // Row 3, leg 4: a combat-damage push that CARRIES a controller is refused by
    // the symmetric half. Seat 0 is a player in this game, so the seated check
    // passes and the kind agreement is what refuses.
    let mut seated_damage = absent.clone();
    *seated_damage.entry = with_controller(absent.entry.as_ref(), serde_json::json!(0));
    assert_eq!(
        seated_damage.entry.by_default_controller(),
        Some(PlayerId(0)),
        "reach guard: the decoded combat-damage entry carries seat 0"
    );
    let mut fresh = runner.state().clone();
    fresh.stack.clear();
    assert_eq!(
        apply_resolved_stack_push(&mut fresh, &seated_damage),
        Err(
            ResolvedStackPushReplayInvariantError::KindControllerMismatch {
                class: StackObjectClass::CombatDamage,
                controller: Some(PlayerId(0)),
            }
        ),
        "row 3: a combat-damage push with a controller is refused"
    );

    // Ordering: a combat-damage push whose controller is NOT a player in the game
    // reports the seat refusal, which this applier checks before the kind
    // agreement.
    let mut unseated_damage = absent.clone();
    *unseated_damage.entry = with_controller(absent.entry.as_ref(), serde_json::json!(99));
    assert_eq!(
        apply_resolved_stack_push(&mut fresh, &unseated_damage),
        Err(ResolvedStackPushReplayInvariantError::UnknownController(
            Some(PlayerId(99))
        )),
        "the seat refusal still reports as itself"
    );
}

/// CR 400.7 + CR 509.1c: the journal point is AFTER the authority binds the
/// force-block source, so the record carries the bound referent itself rather
/// than the state it was derived from — and replay installs that referent
/// without going back to `state.objects` for it.
///
/// This is the test that pins the journal *placement*. Auriok Siege Sled's
/// activated ability is the reachable input shape for
/// `bind_force_block_source_recursive`; journaling above that call records
/// `force_block_attacker: None`.
#[test]
fn recorded_push_carries_the_bound_force_block_source() {
    let mut scenario = GameScenario::new();
    scenario.at_phase(Phase::PreCombatMain);
    scenario.add_basic_land(P0, ManaColor::White);
    let sled = scenario
        .add_creature_from_oracle(P0, "Auriok Siege Sled", 3, 5, AURIOK_SIEGE_SLED)
        .id();
    let blocker = scenario.add_creature(P0, "Steel Wall", 0, 4).id();

    let mut runner = scenario.build();
    make_artifact_creature(&mut runner, sled);
    make_artifact_creature(&mut runner, blocker);

    let pre_state = runner.state().clone();
    let journal_start = pre_state.resolved_rules_journal.entries().len();
    let sled_ref = ObjectIncarnationRef::from_object(&pre_state.objects[&sled]);

    runner
        .act(GameAction::ActivateAbility {
            source_id: sled,
            ability_index: 0,
            payment_mode: CastPaymentMode::Auto,
        })
        .expect("the real force-block ability must activate");
    if let WaitingFor::TargetSelection { .. } = runner.state().waiting_for.clone() {
        runner
            .act(GameAction::SelectTargets {
                targets: vec![TargetRef::Object(blocker)],
            })
            .expect("target the artifact creature that must block");
    }

    // Reach guard: the activated ability is on the stack AND it is the
    // force-block shape, so this fixture reached the binding arm rather than
    // some degenerate no-stamp path.
    let entry = runner
        .state()
        .stack
        .last()
        .expect("CR 602.2a: the activated ability is on the stack")
        .clone();
    let ability = entry
        .ability()
        .expect("an activated ability entry carries its resolved ability");
    assert_eq!(
        ability.force_block_attacker,
        Some(sled_ref),
        "reach-guard: the live entry was bound to its source, so this fixture \
         does reach bind_force_block_source_recursive"
    );

    let pushes = stack_pushes(runner.state(), journal_start);
    let push = pushes
        .iter()
        .find(|push| push.entry.id == entry.id)
        .expect("the activated ability's push must be journaled");
    assert_eq!(push.origin, ResolvedStackPushOrigin::Put);
    // An activated ability has no CR 601.2i finalization phase — its entry is
    // complete when it is pushed — so this is where field-for-field equality
    // between the record and the live entry is a meaningful assertion.
    assert_eq!(
        *push.entry, entry,
        "CR 602.2a: the record is the entry that landed, field for field"
    );

    // THE PLACEMENT ASSERTION. Journaling before the bind records `None` here.
    let recorded_ability = push
        .entry
        .ability()
        .expect("the recorded entry carries its resolved ability");
    assert_eq!(
        recorded_ability.force_block_attacker,
        Some(sled_ref),
        "CR 509.1c: the record is taken after the authority binds the source, so \
         it carries the bound referent, not an unbound ability"
    );

    // Non-rescan proof: replay into a state where the source object no longer
    // exists. A live re-derivation would produce `None`; installing the record
    // verbatim keeps the exact choice-time referent.
    let mut replay = pre_state;
    replay.objects.remove(&sled);
    apply_resolved_stack_push(&mut replay, push)
        .expect("replay must not require the source object to still exist");
    let replayed = replay.stack[push.resulting_position]
        .ability()
        .expect("the replayed entry carries its resolved ability");
    assert_eq!(
        replayed.force_block_attacker,
        Some(sled_ref),
        "CR 400.7: replay installs the recorded referent even with the source \
         gone, so it cannot be a global rescan"
    );
}

/// CR 707.10: a copy put onto the stack journals under the `Copy` origin, and
/// the originals it was copied from journal under `Put`. One command, two
/// origins — the discriminator has to actually discriminate on a real pipeline.
#[test]
fn twincast_copy_journals_a_copy_origin_push() {
    let mut scenario = GameScenario::new();
    scenario.at_phase(Phase::PreCombatMain);
    let mut tokens =
        scenario.add_spell_to_hand_from_oracle(P0, "Raise the Alarm", false, ELVISH_TOKEN_SPELL);
    tokens.with_mana_cost(ManaCost::generic(0));
    let sorcery = tokens.id();
    let mut tw = scenario.add_spell_to_hand_from_oracle(P0, "Twincast", true, TWINCAST);
    tw.with_mana_cost(ManaCost::generic(0));
    let twincast = tw.id();

    let mut runner = scenario.build();
    let journal_start = runner.state().resolved_rules_journal.entries().len();

    let sorcery_card = runner.state().objects[&sorcery].card_id;
    runner
        .act(GameAction::CastSpell {
            object_id: sorcery,
            card_id: sorcery_card,
            targets: vec![],
            payment_mode: CastPaymentMode::Auto,
        })
        .expect("cast the copyable sorcery from hand");
    let twincast_card = runner.state().objects[&twincast].card_id;
    runner
        .act(GameAction::CastSpell {
            object_id: twincast,
            card_id: twincast_card,
            targets: vec![sorcery],
            payment_mode: CastPaymentMode::Auto,
        })
        .expect("cast Twincast targeting the sorcery");
    if let WaitingFor::TargetSelection { .. } = runner.state().waiting_for.clone() {
        runner
            .act(GameAction::SelectTargets {
                targets: vec![TargetRef::Object(sorcery)],
            })
            .expect("target the sorcery with Twincast");
    }

    // CR 405.2: the two casts stacked in order onto an empty stack. Recording
    // the post-push depth instead would make these 1 and 2.
    let casts = stack_pushes(runner.state(), journal_start);
    assert_eq!(
        casts
            .iter()
            .find(|push| push.entry.id == sorcery)
            .expect("the sorcery's push is journaled")
            .resulting_position,
        0,
        "CR 405.2: the first cast occupies index 0"
    );
    assert_eq!(
        casts
            .iter()
            .find(|push| push.entry.id == twincast)
            .expect("Twincast's push is journaled")
            .resulting_position,
        1,
        "CR 405.2: Twincast goes on top of the spell it targets"
    );

    // Resolve only far enough for the copy to be created, so the live stack can
    // be compared against the copy's recorded index.
    let mut copy = None;
    for _ in 0..50 {
        if let Some(found) = stack_pushes(runner.state(), journal_start)
            .into_iter()
            .find(|push| push.origin == ResolvedStackPushOrigin::Copy)
        {
            copy = Some(found);
            break;
        }
        match runner.state().waiting_for.clone() {
            WaitingFor::Priority { .. } => {
                runner.act(GameAction::PassPriority).expect("pass priority");
            }
            WaitingFor::CopyRetarget { .. } => {
                runner
                    .act(GameAction::KeepAllCopyTargets)
                    .expect("the copied sorcery has no targets to change");
            }
            other => panic!("unexpected prompt while resolving Twincast: {other:?}"),
        }
    }
    let copy = copy.expect("CR 707.10: Twincast's resolution must journal a Copy-origin push");

    assert_ne!(
        copy.entry.id, sorcery,
        "the copy is a new stack object, not the original"
    );
    assert_ne!(copy.entry.id, twincast);
    // CR 405.2 on the copy path: the recorded index is where the copy actually
    // sits on the live stack.
    assert_eq!(
        runner.state().stack[copy.resulting_position].id,
        copy.entry.id,
        "CR 405.2: the copy's recorded index is its live stack position"
    );

    // The origin discriminator separates the two authorities: exactly one Copy,
    // and both originals stayed Put.
    let all = stack_pushes(runner.state(), journal_start);
    assert_eq!(
        all.iter()
            .filter(|push| push.origin == ResolvedStackPushOrigin::Copy)
            .count(),
        1,
        "CR 707.10: exactly one copy was put onto the stack"
    );
    assert!(
        all.iter()
            .filter(|push| push.entry.id == sorcery || push.entry.id == twincast)
            .all(|push| push.origin == ResolvedStackPushOrigin::Put),
        "CR 405.1: the cast originals are Put pushes, never Copy"
    );
}

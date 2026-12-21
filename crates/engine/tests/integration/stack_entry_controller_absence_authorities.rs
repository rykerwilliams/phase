//! What each propagating authority answers for a stack entry with no
//! by-default controller (phase 3-ii-b). CR 112.2 and CR 113.8 give a
//! controller to every spell and to every activated or triggered ability on the
//! stack. No card represents a combat-damage object (its kind carries no card
//! id; CR 108.2), so it is not a spell (CR 112.1), and it has neither an
//! activated ability's cost nor a triggered ability's trigger condition
//! (CR 113.3b, CR 113.3c); `StackEntry::combat_damage` builds it with no
//! controller. Every assertion that an authority names no seat shares its board
//! with a controlled entry or object whose seat is named. The private session
//! method `targeting_source_controller` is observed through its one production
//! consumer, the CR 702.21a ward check, and every ward that is asserted not to
//! fire shares its `process_triggers` call with a ward that fires.

use engine::game::ability_utils::parent_target_controller;
use engine::game::derived_views::derive_views;
use engine::game::layers::evaluate_layers;
use engine::game::stack::stack_object_controller;
use engine::game::triggers::process_triggers;
use engine::game::zones::create_object;
use engine::types::ability::{
    ContinuousModification, CostPaidObjectSnapshot, Duration, Effect, ResolvedAbility,
    TargetFilter, TargetRef,
};
use engine::types::card_type::CoreType;
use engine::types::events::GameEvent;
use engine::types::game_state::{
    CastingVariant, CombatDamageSubStep, GameState, LKISnapshot, StackEntry, StackEntryKind,
};
use engine::types::identifiers::{CardId, ObjectId};
use engine::types::keywords::{Keyword, WardCost};
use engine::types::mana::ManaCost;
use engine::types::player::PlayerId;
use engine::types::zones::Zone;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

/// A stack entry with no by-default controller, built by the only
/// constructor that writes absence.
fn controllerless_entry(id: ObjectId, source: ObjectId) -> StackEntry {
    StackEntry::combat_damage(id, source, CombatDamageSubStep::Regular, Vec::new())
}

/// A controlled activated-ability entry: CR 113.8 gives it a controller.
fn activated_entry(id: ObjectId, source: ObjectId, controller: PlayerId) -> StackEntry {
    StackEntry::new(
        id,
        source,
        controller,
        StackEntryKind::ActivatedAbility {
            source_id: source,
            ability: Box::new(ResolvedAbility::new(
                Effect::NoOp,
                Vec::new(),
                source,
                controller,
            )),
        },
    )
}

/// A `Spell` entry for the object `id`, with `controller` as its CR 112.2
/// by-default controller.
fn spell_entry(state: &GameState, id: ObjectId, controller: PlayerId) -> StackEntry {
    StackEntry::new(
        id,
        id,
        controller,
        StackEntryKind::Spell {
            card_id: state.objects[&id].card_id,
            ability: None,
            casting_variant: CastingVariant::Normal,
            actual_mana_spent: 0,
        },
    )
}

/// An object in `zone`, owned by `owner`, with its base characteristics
/// marked initialized so the layers pass does not re-derive them.
fn object_in(state: &mut GameState, owner: PlayerId, card: u64, zone: Zone) -> ObjectId {
    let id = create_object(state, CardId(card), owner, format!("Object {card}"), zone);
    state
        .objects
        .get_mut(&id)
        .expect("create_object adds the row")
        .base_characteristics_initialized = true;
    id
}

/// A last-known record naming `controller`. A record carries no object id, so
/// it is taken from a donor object and can be filed under any id.
fn record_naming(state: &mut GameState, controller: PlayerId, card: u64) -> LKISnapshot {
    let donor = object_in(state, controller, card, Zone::Graveyard);
    let mut record = state.objects[&donor].snapshot_public_characteristics();
    record.controller = controller;
    record
}

/// V-608-POP, `stack_object_controller` (propagate): an entry with no
/// by-default controller and no object row under its id answers `None`; a
/// controlled entry on the same board answers its seat.
#[test]
fn stack_object_controller_names_no_controller_for_a_controllerless_entry() {
    let mut state = GameState::new_two_player(42);
    let source = object_in(&mut state, P1, 1, Zone::Battlefield);
    let (absent, controlled) = (ObjectId(9_001), ObjectId(9_002));
    state.stack.push_back(controllerless_entry(absent, absent));
    state
        .stack
        .push_back(activated_entry(controlled, source, P1));
    assert!(
        state.objects.get(&absent).is_none() && state.objects.get(&controlled).is_none(),
        "reach: neither entry id has an object row, so the by-default arm answers"
    );
    let entry = |id: ObjectId| {
        state
            .stack
            .iter()
            .find(|entry| entry.id == id)
            .expect("pushed above")
            .clone()
    };
    assert_eq!(stack_object_controller(&state, &entry(absent)), None);
    assert_eq!(
        stack_object_controller(&state, &entry(controlled)),
        Some(P1)
    );
}

/// V-608, `last_known_permanent_controller` (short-circuit), seen from the
/// `pub` entry point `parent_target_controller`. A last-known record naming P1
/// is filed under each of three ids: the controllerless entry's, the controlled
/// ability entry's and an id off the stack. The controllerless stack object
/// still names no controller: no card represents it and it was never in another
/// zone, so a record under its id is another object's (CR 400.7). What callers
/// observe: `find_map` passes over it to the next target, and with none, to
/// `effect_context_object`.
#[test]
fn the_stack_rung_short_circuits_past_a_hostile_last_known_record() {
    let mut state = GameState::new_two_player(42);
    let source = object_in(&mut state, P0, 1, Zone::Battlefield);
    let absent = ObjectId(9_001); // a controllerless stack entry
    let controlled = ObjectId(9_002); // an ability entry controlled by P0
    let departed = ObjectId(9_003); // off the stack and off the battlefield
    for (id, card) in [(absent, 11), (controlled, 12), (departed, 13)] {
        let record = record_naming(&mut state, P1, card);
        state.lki_cache.insert(id, record);
        assert!(
            state.objects.get(&id).is_none(),
            "reach: no object row under {id:?}"
        );
    }
    state
        .stack
        .push_back(activated_entry(controlled, source, P0));
    state.stack.push_back(controllerless_entry(absent, absent));
    let targeting =
        |targets: Vec<TargetRef>| ResolvedAbility::new(Effect::NoOp, targets, source, P0);

    assert_eq!(
        parent_target_controller(&targeting(vec![TargetRef::Object(departed)]), &state),
        Some(P1),
        "reach: off the stack, the last-known record answers"
    );
    assert_eq!(
        parent_target_controller(&targeting(vec![TargetRef::Object(controlled)]), &state),
        Some(P0),
        "paired positive: a controlled stack object answers its own seat, not the record's"
    );
    assert_eq!(
        parent_target_controller(&targeting(vec![TargetRef::Object(absent)]), &state),
        None,
        "the controllerless stack object names no controller; falling through to the \
         record would answer P1"
    );
    assert_eq!(
        parent_target_controller(
            &targeting(vec![TargetRef::Object(absent), TargetRef::Player(P0)]),
            &state
        ),
        Some(P0),
        "callers see the next target's answer"
    );
    let mut with_context = targeting(vec![TargetRef::Object(absent)]);
    let context_object = object_in(&mut state, P0, 14, Zone::Graveyard);
    with_context.effect_context_object = Some(CostPaidObjectSnapshot {
        object_id: context_object,
        lki: record_naming(&mut state, P0, 15),
        incarnation: 0,
    });
    assert_eq!(
        parent_target_controller(&with_context, &state),
        Some(P0),
        "with no further target, callers see the context object's recorded controller"
    );
}

/// V-R2: no seat is attributed to a controllerless entry in `DerivedViews`,
/// and the controlled entries on the same board report their own seats: a
/// stolen spell (object row in `Zone::Stack`), an ability entry (no object
/// row) and a spell announced from exile (row outside `Zone::Stack`, so its
/// by-default seat). A revert that totals absence into a seat reds here on
/// `PlayerId(0)` as on any other seat.
#[test]
fn derived_views_attribute_no_seat_to_a_controllerless_entry() {
    let mut state = GameState::new_two_player(42);
    let thief_source = object_in(&mut state, P0, 1, Zone::Battlefield);
    let stolen = object_in(&mut state, P1, 2, Zone::Stack);
    let entry = spell_entry(&state, stolen, P1);
    state.stack.push_back(entry);
    let announced = object_in(&mut state, P0, 3, Zone::Exile);
    let entry = spell_entry(&state, announced, P1);
    state.stack.push_back(entry);
    let ability = ObjectId(9_101);
    state
        .stack
        .push_back(activated_entry(ability, thief_source, P1));
    let absent = ObjectId(9_102);
    state.stack.push_back(controllerless_entry(absent, absent));
    // CR 613.1b: P0 takes control of the spell on the stack.
    state.add_transient_continuous_effect(
        thief_source,
        P0,
        Duration::UntilEndOfTurn,
        TargetFilter::SpecificObject { id: stolen },
        vec![ContinuousModification::ChangeController],
        None,
    );
    evaluate_layers(&mut state);
    assert_eq!(
        state.objects[&stolen].controller, P0,
        "reach: the steal applied"
    );
    assert_eq!(
        state.objects[&announced].controller, P0,
        "reach: the exiled card's row holds its owner"
    );
    assert!(
        state.objects.get(&absent).is_none() && state.objects.get(&ability).is_none(),
        "reach: no object row under either entry id"
    );

    let views = derive_views(&state, None);
    let detail = |id: ObjectId| {
        views
            .stack_entry_details
            .get(&id)
            .expect("every stack entry has a detail row")
    };
    assert_eq!(
        detail(absent).kind_label,
        "Combat damage",
        "reach: the row is projected"
    );
    assert_eq!(
        detail(absent).controller,
        None,
        "no seat is attributed to a controllerless entry"
    );
    assert_eq!(detail(ability).controller, Some(P1));
    assert_eq!(detail(stolen).controller, Some(P0));
    assert_eq!(detail(announced).controller, Some(P1));

    let wire = |id: ObjectId| serde_json::to_value(detail(id)).expect("a detail row serializes");
    assert_eq!(
        wire(absent).get("controller"),
        None,
        "absence is an omitted key, not `null` and not a seat"
    );
    assert_eq!(
        wire(ability).get("controller"),
        Some(&serde_json::json!(1)),
        "paired positive: a controlled row carries its seat"
    );
}

/// V-LAYERS-SKIP: a full layers pass seeds no seat for a controllerless entry
/// and clears none. The fixture gives the combat-damage entry's id an object
/// row in `Zone::Stack` (no production code constructs a combat-damage entry
/// before parent-charter 3c), so the reset loop body runs for it and resets
/// its keywords to base. Its pre-pass seat (P1) differs from its owner (P0),
/// so a clear to the owner reds. Paired positive: a controlled spell whose
/// pre-pass seat (P0) differs from its by-default seat (P1) is re-seeded on
/// the same board.
#[test]
fn a_layers_pass_seeds_no_seat_for_a_controllerless_entry_and_clears_none() {
    let mut state = GameState::new_two_player(42);
    let absent = object_in(&mut state, P0, 1, Zone::Stack);
    {
        let row = state.objects.get_mut(&absent).expect("created above");
        row.controller = P1;
        row.keywords = vec![Keyword::Flying];
    }
    state.stack.push_back(controllerless_entry(absent, absent));
    let spell = object_in(&mut state, P1, 2, Zone::Stack);
    state
        .objects
        .get_mut(&spell)
        .expect("created above")
        .controller = P0;
    let entry = spell_entry(&state, spell, P1);
    state.stack.push_back(entry);

    evaluate_layers(&mut state);

    assert!(
        state.objects[&absent].keywords.is_empty(),
        "reach: the reset loop ran for the controllerless entry's row"
    );
    assert_eq!(
        state.objects[&absent].controller, P1,
        "skip: no seat seeded, and none cleared to the owner (P0)"
    );
    assert_eq!(
        state.objects[&spell].controller, P1,
        "paired positive: the controlled spell is re-seeded to its CR 112.2 seat"
    );
}

/// A battlefield creature with ward {2}, owned and controlled by `controller`.
fn warded_creature(state: &mut GameState, controller: PlayerId, card: u64) -> ObjectId {
    let id = create_object(
        state,
        CardId(card),
        controller,
        format!("Ward Creature {card}"),
        Zone::Battlefield,
    );
    let obj = state
        .objects
        .get_mut(&id)
        .expect("create_object adds the row");
    obj.card_types.core_types.push(CoreType::Creature);
    obj.entered_battlefield_turn = Some(1);
    obj.keywords
        .push(Keyword::Ward(WardCost::Mana(ManaCost::generic(2))));
    id
}

/// A two-player board with P0 active and an empty stack.
fn ward_board() -> GameState {
    let mut state = GameState::new_two_player(42);
    state.active_player = P0;
    state
}

/// `warded` becomes the target of something from `source`. The event's own
/// `source_controller` is set to the warded permanent's controller, so a ward
/// trigger that fires read its seat from the stack or a row, not from the event.
fn becomes_target(warded: ObjectId, warded_controller: PlayerId, source: ObjectId) -> GameEvent {
    GameEvent::BecomesTarget {
        target: TargetRef::Object(warded),
        source_id: source,
        source_controller: warded_controller,
        targeter: None,
    }
}

fn ward_triggers(state: &GameState, warded: ObjectId) -> usize {
    state
        .stack
        .iter()
        .filter(|entry| {
            entry.source_id == warded
                && matches!(entry.kind, StackEntryKind::TriggeredAbility { .. })
        })
        .count()
}

/// `entry` decoded from its own wire form with the controller key set to
/// `null`, which decodes to no by-default controller (3-ii-a's V-C2). A spell
/// or ability with no controller is an object no rule produces (CR 112.2 +
/// CR 113.8). Journal replay refuses a push of one (`apply_resolved_stack_push`,
/// `KindControllerMismatch`), and a persisted restore
/// (`PersistedGameState::prepare_for_restore`, `UnsupportedStackObject`) and the
/// cast-undo decode refuse a state with one on the stack, in the resolving slot
/// or in a departed-stack record, or with a resolution fence capturing one. Its
/// caller, `ward_reads_a_controllerless_spell_or_ability_from_its_own_row`,
/// pushes the decoded entry onto `board.stack` directly, to exercise the read
/// authorities past those gates.
fn decoded_without_controller(entry: StackEntry) -> StackEntry {
    let mut wire = serde_json::to_value(entry).expect("an entry serializes");
    wire.as_object_mut()
        .expect("an entry serializes as a JSON object")
        .insert("controller".to_string(), serde_json::Value::Null);
    serde_json::from_value(wire).expect("a `null` controller decodes")
}

/// V-608-POP, `targeting_source_controller`, through its one production
/// consumer: ward fires when the spell or ability that targeted is controlled
/// by a seat other than the warded permanent's (CR 702.21a). Targets are chosen
/// for spells and abilities (CR 115.1), so a combat-damage entry from the same
/// source is never the object that targeted and never decides.
///
/// Board 1, a hostile stack shape: a controllerless combat-damage entry from
/// the source sits above P0's ability from the same source, the source's
/// object row names P1, and the ability targets P1's warded creature. The ability's controller (P0,
/// CR 113.8) answers and ward fires. Answering `None` at the combat-damage
/// entry, or the source's row (P1) after it, does not fire ward.
///
/// Board 2, the seats swapped: the ability is P1's, the source's row is P0's,
/// and the targeted creature is P1's. The ability's controller is the warded
/// creature's own, so ward does not fire; the source's row (P0) would fire it.
/// In the same `process_triggers` call P1's spell targets P0's warded creature,
/// and that ward fires.
#[test]
fn ward_answers_from_the_ability_beneath_a_combat_damage_entry() {
    let mut board = ward_board();
    let warded = warded_creature(&mut board, P1, 10);
    let source = create_object(
        &mut board,
        CardId(20),
        P1,
        "Source".to_string(),
        Zone::Battlefield,
    );
    board
        .stack
        .push_back(activated_entry(ObjectId(9_201), source, P0));
    board
        .stack
        .push_back(controllerless_entry(ObjectId(9_202), source));
    assert_eq!(
        board
            .stack
            .back()
            .map(|entry| (entry.source_id, entry.by_default_controller())),
        Some((source, None)),
        "reach: the topmost entry from the source is the controllerless one"
    );
    process_triggers(&mut board, &[becomes_target(warded, P1, source)]);
    assert_eq!(
        ward_triggers(&board, warded),
        1,
        "the ability's controller (P0) answers and ward fires"
    );

    let mut board = ward_board();
    let warded = warded_creature(&mut board, P1, 10);
    let source = create_object(
        &mut board,
        CardId(20),
        P0,
        "Source".to_string(),
        Zone::Battlefield,
    );
    let control = warded_creature(&mut board, P0, 30);
    let spell = create_object(&mut board, CardId(40), P1, "Spell".to_string(), Zone::Stack);
    let entry = spell_entry(&board, spell, P1);
    board.stack.push_back(entry);
    board
        .stack
        .push_back(activated_entry(ObjectId(9_203), source, P1));
    board
        .stack
        .push_back(controllerless_entry(ObjectId(9_204), source));
    process_triggers(
        &mut board,
        &[
            becomes_target(warded, P1, source),
            becomes_target(control, P0, spell),
        ],
    );
    assert_eq!(
        ward_triggers(&board, control),
        1,
        "control: P1's spell targets P0's warded creature and ward fires"
    );
    assert_eq!(
        ward_triggers(&board, warded),
        0,
        "the ability is P1's, the warded creature's own controller, so ward does not fire"
    );
}

/// V-608-POP, `targeting_source_controller`, for a spell or ability entry
/// with no by-default controller (a decoded payload's). The topmost candidate
/// decides, from its own object row under its id, else `None`.
///
/// P0's ability from the source, then a decoded controllerless ability from the
/// same source above it; the source's row is P0's, and the ability targets P1's
/// warded creature. The decoded ability has no object row, so no controller is
/// named and ward does not fire. Skipping it for the deeper ability (P0), or
/// reading the source's row (P0), fires ward.
///
/// In the same `process_triggers` call a decoded controllerless spell, whose
/// own object row is P1's, targets P0's warded creature: its row answers and
/// ward fires. Answering `None` for it without reading its row does not.
#[test]
fn ward_reads_a_controllerless_spell_or_ability_from_its_own_row() {
    let mut board = ward_board();
    let warded = warded_creature(&mut board, P1, 10);
    let source = create_object(
        &mut board,
        CardId(20),
        P0,
        "Source".to_string(),
        Zone::Battlefield,
    );
    let control = warded_creature(&mut board, P0, 30);
    let spell = create_object(&mut board, CardId(40), P1, "Spell".to_string(), Zone::Stack);
    let entry = spell_entry(&board, spell, P1);
    board.stack.push_back(decoded_without_controller(entry));
    board
        .stack
        .push_back(activated_entry(ObjectId(9_205), source, P0));
    let decoded_ability = ObjectId(9_206);
    board
        .stack
        .push_back(decoded_without_controller(activated_entry(
            decoded_ability,
            source,
            P0,
        )));
    assert_eq!(
        board
            .stack
            .iter()
            .filter(|entry| entry.by_default_controller().is_none())
            .map(|entry| entry.id)
            .collect::<Vec<_>>(),
        vec![spell, decoded_ability],
        "reach: the spell and the top ability decoded with no controller"
    );
    assert!(
        board.objects.get(&decoded_ability).is_none() && board.objects[&spell].controller == P1,
        "reach: the decoded ability has no object row, and the spell's row is P1's"
    );
    process_triggers(
        &mut board,
        &[
            becomes_target(warded, P1, source),
            becomes_target(control, P0, spell),
        ],
    );
    assert_eq!(
        ward_triggers(&board, control),
        1,
        "the decoded spell's own row (P1) answers and ward fires"
    );
    assert_eq!(
        ward_triggers(&board, warded),
        0,
        "the decoded ability names no controller, so ward does not fire"
    );
}

/// A combat-damage entry with a by-default controller written in. No production
/// constructor or write builds such an entry: `StackEntry::combat_damage` writes
/// no controller, and `replace_controller` writes no seat into a combat-damage
/// entry. `StackEntry::new` takes any kind. Journal replay refuses a push of one
/// (`apply_resolved_stack_push`: `UnknownController` when its seat is not a
/// player in the game, otherwise `KindControllerMismatch`), and a persisted
/// restore (`PersistedGameState::prepare_for_restore`) and the cast-undo decode
/// refuse every combat-damage entry on the stack or in the resolving slot
/// (`GameState::live_stack_holds_combat_damage`). A departed-stack record
/// holding one, or a resolution fence capturing one with a seat, is still
/// admitted; neither is used here. Its caller,
/// `ward_never_takes_a_controlled_combat_damage_entry_as_the_targeter`, pushes
/// the entry onto `board.stack` directly, on purpose: it proves that
/// `targeting_source_controller` passes over a combat-damage entry by its kind,
/// not by a missing controller.
fn controlled_combat_damage_entry(
    id: ObjectId,
    source: ObjectId,
    controller: PlayerId,
) -> StackEntry {
    StackEntry::new(
        id,
        source,
        controller,
        StackEntryKind::CombatDamage {
            sub_step: CombatDamageSubStep::Regular,
            assignments: Vec::new(),
        },
    )
}

/// V-608-POP, `targeting_source_controller`: a combat-damage entry is passed
/// over by its kind, not by a missing controller, so one with a controller is
/// never the object that targeted either.
///
/// Board 1: a combat-damage entry from the source, with P1 as its seat, sits
/// above P0's ability from the same source; the source's object row names P1,
/// and the ability targets P1's warded creature. The ability's controller (P0)
/// answers and ward fires. Answering the combat-damage entry's seat (P1) does
/// not fire ward.
///
/// Board 2: a combat-damage entry from the source, with P0 as its seat, is the
/// only entry from the source; the source's object row names P1, and P1's
/// warded creature is targeted. With no spell or ability entry from the source,
/// the source's row (P1) answers and ward does not fire; the combat-damage
/// entry's seat (P0) would fire it. In the same `process_triggers` call P1's
/// spell targets P0's warded creature, and that ward fires.
#[test]
fn ward_never_takes_a_controlled_combat_damage_entry_as_the_targeter() {
    let mut board = ward_board();
    let warded = warded_creature(&mut board, P1, 10);
    let source = create_object(
        &mut board,
        CardId(20),
        P1,
        "Source".to_string(),
        Zone::Battlefield,
    );
    board
        .stack
        .push_back(activated_entry(ObjectId(9_207), source, P0));
    board
        .stack
        .push_back(controlled_combat_damage_entry(ObjectId(9_208), source, P1));
    assert_eq!(
        board
            .stack
            .back()
            .map(|entry| (entry.source_id, entry.by_default_controller())),
        Some((source, Some(P1))),
        "reach: the topmost entry from the source is a combat-damage entry with a seat"
    );
    process_triggers(&mut board, &[becomes_target(warded, P1, source)]);
    assert_eq!(
        ward_triggers(&board, warded),
        1,
        "the ability's controller (P0) answers and ward fires"
    );

    let mut board = ward_board();
    let warded = warded_creature(&mut board, P1, 10);
    let source = create_object(
        &mut board,
        CardId(20),
        P1,
        "Source".to_string(),
        Zone::Battlefield,
    );
    let control = warded_creature(&mut board, P0, 30);
    let spell = create_object(&mut board, CardId(40), P1, "Spell".to_string(), Zone::Stack);
    let entry = spell_entry(&board, spell, P1);
    board.stack.push_back(entry);
    board
        .stack
        .push_back(controlled_combat_damage_entry(ObjectId(9_209), source, P0));
    process_triggers(
        &mut board,
        &[
            becomes_target(warded, P1, source),
            becomes_target(control, P0, spell),
        ],
    );
    assert_eq!(
        ward_triggers(&board, control),
        1,
        "control: P1's spell targets P0's warded creature and ward fires"
    );
    assert_eq!(
        ward_triggers(&board, warded),
        0,
        "no spell or ability from the source: its row (P1) answers, so no ward"
    );
}

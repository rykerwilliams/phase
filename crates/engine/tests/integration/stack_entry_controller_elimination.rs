//! Phase 3-iii's elimination legs for a stack object with no by-default
//! controller: parent-charter row 1 (CR 800.4a's stack sweep) and its
//! resolution-frame leg; and phase 4's planar-handoff row (CR 901.10b).
//!
//! Each calls `elimination::eliminate_player` directly; none is a cast-pipeline
//! test. They assert which stack objects and which resolution frame survive a
//! departure, and how the objects reached the stack does not bear on that.

use engine::game::elimination::eliminate_player;
use engine::game::layers::evaluate_layers;
use engine::game::scenario::{GameScenario, P0, P1};
use engine::game::stack::stack_object_controller;
use engine::game::zones::create_object;
use engine::types::ability::{
    ContinuousModification, Duration, Effect, QuantityExpr, ResolvedAbility, TargetFilter,
};
use engine::types::card_type::CoreType;
use engine::types::format::FormatConfig;
use engine::types::game_state::{
    CastingVariant, CombatDamageSubStep, GameState, PendingSpellResolution, StackEntry,
    StackEntryKind,
};
use engine::types::identifiers::{CardId, ObjectId};
use engine::types::player::PlayerId;
use engine::types::zones::Zone;

const P2: PlayerId = PlayerId(2);
const P3: PlayerId = PlayerId(3);

/// Four seats, so one departure leaves three players and the game goes on
/// (CR 800.4).
fn four_seat_state(seed: u64) -> GameState {
    GameScenario::new_n_player(4, seed).build().state().clone()
}

/// An entry with no by-default controller and no object row, from the
/// constructor that writes none.
fn controllerless_entry(id: ObjectId) -> StackEntry {
    StackEntry::combat_damage(id, id, CombatDamageSubStep::Regular, Vec::new())
}

/// A triggered ability from `source_id`; CR 113.8 makes `controller` its
/// controller. It has no object row, so it answers from its own entry.
fn triggered_entry(id: ObjectId, source_id: ObjectId, controller: PlayerId) -> StackEntry {
    StackEntry::new(
        id,
        source_id,
        controller,
        StackEntryKind::TriggeredAbility {
            source_id,
            ability: Box::new(ResolvedAbility::new(
                Effect::Draw {
                    count: QuantityExpr::Fixed { value: 1 },
                    target: TargetFilter::Controller,
                },
                Vec::new(),
                source_id,
                controller,
            )),
            condition: None,
            trigger_event: None,
            description: None,
            source_name: String::new(),
            subject_match_count: None,
            die_result: None,
            provenance: None,
        },
    )
}

fn creature(state: &mut GameState, owner: PlayerId, name: &str, card: u64) -> ObjectId {
    let id = create_object(
        state,
        CardId(card),
        owner,
        name.to_string(),
        Zone::Battlefield,
    );
    let obj = state.objects.get_mut(&id).unwrap();
    obj.card_types.core_types.push(CoreType::Creature);
    obj.base_card_types = obj.card_types.clone();
    obj.power = Some(2);
    obj.toughness = Some(2);
    obj.base_power = Some(2);
    obj.base_toughness = Some(2);
    obj.base_characteristics_initialized = true;
    id
}

/// An instant card on the stack, owned by `owner`, with its base characteristics
/// initialized so a layers pass seeds it.
fn instant_on_stack(state: &mut GameState, owner: PlayerId, name: &str, card: u64) -> ObjectId {
    let id = create_object(state, CardId(card), owner, name.to_string(), Zone::Stack);
    let obj = state.objects.get_mut(&id).unwrap();
    obj.card_types.core_types.push(CoreType::Instant);
    obj.base_card_types = obj.card_types.clone();
    obj.base_characteristics_initialized = true;
    id
}

/// CR 112.2: `caster` put the spell on the stack and controls it by default.
fn push_spell(state: &mut GameState, id: ObjectId, caster: PlayerId) {
    let card_id = state.objects[&id].card_id;
    state.stack.push_back(StackEntry::new(
        id,
        id,
        caster,
        StackEntryKind::Spell {
            card_id,
            ability: None,
            casting_variant: CastingVariant::Normal,
            actual_mana_spent: 0,
        },
    ));
}

/// CR 613.1b: `thief` controls `id` until end of turn.
fn steal(state: &mut GameState, source_id: ObjectId, thief: PlayerId, id: ObjectId) {
    state.add_transient_continuous_effect(
        source_id,
        thief,
        Duration::UntilEndOfTurn,
        TargetFilter::SpecificObject { id },
        vec![ContinuousModification::ChangeController],
        None,
    );
}

/// Each stack entry with its live controller, bottom first.
fn on_stack(state: &GameState) -> Vec<(ObjectId, Option<PlayerId>)> {
    state
        .stack
        .iter()
        .map(|entry| (entry.id, stack_object_controller(state, entry)))
        .collect()
}

/// V-R1, parent-charter row 1. CR 800.4a: when a player leaves, "if that player
/// controlled any objects on the stack not represented by cards, those objects cease
/// to exist." An object no player controls was not the leaver's, so it is not swept,
/// and it survives the departure.
///
/// Three controls share the board: the leaver's own triggered ability is swept; a
/// third seat's is not; and a spell the leaver cast, which a surviving player now
/// controls (CR 613.1b), is not, because the sweep asks who controls each object as
/// the player leaves, not who put it there.
///
/// REVERT-FAILING: respell the sweep's predicate in `elimination.rs` in its negative
/// form, "not controlled by a seat other than the leaver", and the controllerless
/// entry is swept beside the leaver's trigger while the controls stay as they are.
#[test]
fn a_controllerless_stack_object_survives_a_player_leaving() {
    let mut state = four_seat_state(31);
    let (leaver, thief, third, owner) = (P0, P1, P2, P3);
    let absent = ObjectId(9_601);
    let leavers_trigger = ObjectId(9_602);
    let thirds_trigger = ObjectId(9_603);
    let leaver_source = creature(&mut state, leaver, "Leaver's Source", 9_611);
    let third_source = creature(&mut state, third, "Third Seat's Source", 9_612);
    let thief_source = creature(&mut state, thief, "Threaten Source", 9_613);
    let spell = instant_on_stack(&mut state, owner, "Cast By The Leaver", 9_614);
    state.stack.push_back(controllerless_entry(absent));
    state
        .stack
        .push_back(triggered_entry(leavers_trigger, leaver_source, leaver));
    state
        .stack
        .push_back(triggered_entry(thirds_trigger, third_source, third));
    push_spell(&mut state, spell, leaver);
    steal(&mut state, thief_source, thief, spell);
    evaluate_layers(&mut state);

    assert!(
        [absent, leavers_trigger, thirds_trigger]
            .iter()
            .all(|id| !state.objects.contains_key(id)),
        "reach: no stack ability here has an object row, so each answers from its entry"
    );
    assert_eq!(
        on_stack(&state),
        vec![
            (absent, None),
            (leavers_trigger, Some(leaver)),
            (thirds_trigger, Some(third)),
            (spell, Some(thief)),
        ],
        "reach: one entry with no controller, and one control for each other answer"
    );

    eliminate_player(&mut state, leaver, &mut Vec::new());

    assert_eq!(
        on_stack(&state),
        vec![
            (absent, None),
            (thirds_trigger, Some(third)),
            (spell, Some(thief))
        ],
        "only the leaver's own ability ceases to exist; the entry with no controller, the \
         third seat's ability and the stolen spell stay"
    );
}

/// The V-R1F board, hand-built the way `elimination.rs`'s
/// `elimination_keys_the_active_spell_frame_on_the_caster_not_the_thief` builds its
/// own: a paused permanent-spell resolution frame over a creature card `caster` owns
/// on the stack, whose caster is `caster` and whose live controller field names
/// `thief`. No control-changing effect is installed, because only the frame's two
/// fields are under test. An entry with no controller is on the stack.
fn frame_board(seed: u64, caster: PlayerId, thief: PlayerId, absent: ObjectId) -> GameState {
    let mut state = four_seat_state(seed);
    let spell = create_object(
        &mut state,
        CardId(9_621),
        caster,
        "Paused Stolen Permanent Spell".to_string(),
        Zone::Stack,
    );
    let obj = state.objects.get_mut(&spell).unwrap();
    obj.card_types.core_types.push(CoreType::Creature);
    obj.base_card_types = obj.card_types.clone();
    state.stack.push_back(controllerless_entry(absent));
    state.push_spell_resolution(PendingSpellResolution {
        object_id: spell,
        controller: thief,
        casting_variant: CastingVariant::Normal,
        cast_from_zone: None,
        cast_controller: Some(caster),
        cast_timing_permission: None,
        spell_targets: vec![],
        actual_mana_spent: 0,
        kickers_paid: vec![],
        additional_cost_payment_count: 0,
        additional_cost_payments: vec![],
        convoked_creatures: vec![],
    });
    assert!(
        state
            .active_spell_resolution()
            .is_some_and(|frame| frame.controller == thief && frame.cast_controller == Some(caster)),
        "reach: the frame's live controller and its caster differ"
    );
    assert_eq!(
        on_stack(&state),
        vec![(absent, None)],
        "reach: the entry with no controller is on the stack"
    );
    state
}

/// V-R1F, row 1's resolution-frame leg, both legs in one assertion. CR 800.4a: when
/// the THIEF leaves, the effect giving them control ends and the spell keeps
/// resolving for its caster, so the frame stays; when the CASTER leaves, the spell,
/// which they own, leaves the game with them, and the frame is torn down. Each
/// board carries the entry with no controller (`frame_board` pins it before the
/// departure, which is the reach guard), and it survives both departures.
///
/// The frame's `cast_controller` and `controller` name different players, the only
/// shape in which keying the teardown on the live controller differs from keying it
/// on the caster, so this leg owns its sharpness (rev 5 §9/M4).
///
/// REVERT-FAILING: key `do_eliminate`'s frame teardown on `psr.controller` (rev 5
/// §9/F3's substitute mutation) and both legs flip.
#[test]
fn the_resolution_frame_follows_its_caster_beside_a_controllerless_entry() {
    let (caster, thief, absent) = (P0, P1, ObjectId(9_631));
    let mut thief_leaves = frame_board(41, caster, thief, absent);
    eliminate_player(&mut thief_leaves, thief, &mut Vec::new());
    let mut caster_leaves = frame_board(42, caster, thief, absent);
    eliminate_player(&mut caster_leaves, caster, &mut Vec::new());

    assert_eq!(
        [
            thief_leaves.active_spell_resolution().is_some(),
            caster_leaves.active_spell_resolution().is_some(),
        ],
        [true, false],
        "the frame stays when the thief leaves and is torn down when the caster leaves"
    );
    assert_eq!(
        [on_stack(&thief_leaves), on_stack(&caster_leaves)],
        [vec![(absent, None)], vec![(absent, None)]],
        "the entry with no controller survives both departures"
    );
}

/// The planar-handoff row, CR 901.10b: "Abilities from phenomena owned by a player
/// who left the game remain on the stack controlled by the new planar controller."
/// The phenomenon's own triggered ability RECEIVES the new planar controller, which
/// is the reach guard. A combat-damage entry from the same source, which no rule
/// gives a controller (CR 112.2, CR 113.8), keeps none, because the write
/// authority refuses the seat. The board is synthetic: a phenomenon deals no combat
/// damage, and the entry is there only so the handoff's write meets a kind with no
/// controller. The row runs the production departure, `eliminate_player`, which
/// calls the handoff between its own steps; the sweep after it (CR 800.4a) keeps
/// both entries, the trigger because P1 now controls it and the combat-damage
/// entry because it has no controller.
///
/// REVERT-FAILING: make `StackEntry::replace_controller` write the seat for
/// combat damage too, and the controllerless entry is handed P1.
#[test]
fn the_planar_handoff_moves_a_phenomenon_ability_and_gives_a_controllerless_entry_no_seat() {
    let mut state = four_seat_state(0x0901_010B);
    state.format_config = FormatConfig::planechase();
    let phenomenon = create_object(
        &mut state,
        CardId(9_801),
        P0,
        "Fixture Phenomenon".to_string(),
        Zone::Command,
    );
    state
        .objects
        .get_mut(&phenomenon)
        .expect("the phenomenon exists")
        .card_types
        .core_types
        .push(CoreType::Phenomenon);
    state.planar_controller = Some(P0);
    state
        .stack
        .push_back(triggered_entry(ObjectId(9_802), phenomenon, P0));
    state.stack.push_back(StackEntry::combat_damage(
        ObjectId(9_803),
        phenomenon,
        CombatDamageSubStep::Regular,
        Vec::new(),
    ));
    let damage_before = state.stack[1].clone();

    eliminate_player(&mut state, P0, &mut Vec::new());

    let entry = |id: ObjectId| {
        state
            .stack
            .iter()
            .find(|entry| entry.id == id)
            .cloned()
            .unwrap_or_else(|| panic!("entry {id:?} is still on the stack"))
    };
    assert_eq!(
        state.planar_controller,
        Some(P1),
        "reach guard: P1, the next seat, is the new planar controller"
    );
    assert_eq!(
        entry(ObjectId(9_802)).by_default_controller(),
        Some(P1),
        "reach guard: the phenomenon's triggered ability is handed to P1"
    );
    assert_eq!(
        entry(ObjectId(9_803)),
        damage_before,
        "the combat-damage entry is untouched by the handoff"
    );
    assert_eq!(
        entry(ObjectId(9_803)).by_default_controller(),
        None,
        "and still has no controller"
    );
}

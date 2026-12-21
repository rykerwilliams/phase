//! An absent by-default controller (CR 112.2, CR 113.8) on a stack entry:
//! `StackEntry::combat_damage` is the constructor that writes it, and the
//! entry's wire form, its decode, a whole-state round trip and the resolution
//! fence's capture each keep it absent rather than turning it into a seat. The
//! restore rows at the end show the other side: a persisted spell or ability
//! entry, or a fence capturing one, with no controller decodes and is then
//! refused by `PersistedGameState::prepare_for_restore`, and a persisted cast's
//! undo record that would put one on the stack is refused when the cancel
//! replays it.

use std::collections::{BTreeMap, BTreeSet};

use engine::game::engine::EngineError;
use engine::game::scenario::{GameRunner, GameScenario};
use engine::game::zones::create_object;
use engine::types::ability::{Effect, ResolvedAbility};
use engine::types::actions::GameAction;
use engine::types::card_type::CoreType;
use engine::types::game_state::{
    controlled_by_other_seat, AssignedCombatDamage, AssignedDamageRecipient, CastPaymentMode,
    CastingVariant, CombatDamageSubStep, DepartedStackSpell, GameState, PersistedGameState,
    PersistedRestoreError, StackEntry, StackEntryKind, StackResolutionAutoPassOverlay,
    StackResolutionBudget, StackResolutionEntryFence, StackResolutionPolicy,
    StackResolutionSession, WaitingFor,
};
use engine::types::identifiers::{CardId, ObjectId, ObjectIncarnationRef};
use engine::types::mana::{ManaColor, ManaCost, ManaCostShard};
use engine::types::phase::Phase;
use engine::types::player::PlayerId;
use engine::types::zones::Zone;
use serde_json::{json, Map, Value};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

/// The seat inside every controlled entry's `ResolvedAbility`, a constant that
/// does not follow the entry's own `controller` argument.
const ABILITY_SEAT: PlayerId = PlayerId(0);

/// A controlled ACTIVATED-ability entry: CR 113.8 gives it a controller.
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
                ABILITY_SEAT,
            )),
        },
    )
}

/// One frozen assignment, so a dropped payload is visible.
fn frozen_assignments() -> Vec<AssignedCombatDamage> {
    vec![AssignedCombatDamage {
        source: ObjectIncarnationRef::of(ObjectId(3), 1),
        target: AssignedDamageRecipient::Player(P1),
        amount: 2,
    }]
}

/// A controllerless entry, built by the only constructor that writes absence.
fn controllerless_entry(id: ObjectId) -> StackEntry {
    StackEntry::combat_damage(id, id, CombatDamageSubStep::Regular, frozen_assignments())
}

/// V-CTOR-PAIR: `new` writes the seat it is given and `combat_damage` writes
/// none, and the term-1a and term-1b questions both answer `false` for the
/// controllerless entry from EITHER seat.
#[test]
fn constructors_write_presence_exactly_by_kind() {
    let controlled = activated_entry(ObjectId(1), ObjectId(2), P0);
    assert_eq!(controlled.by_default_controller(), Some(P0));

    let expected_assignments = frozen_assignments();
    let entry = StackEntry::combat_damage(
        ObjectId(5),
        ObjectId(6),
        CombatDamageSubStep::Regular,
        expected_assignments.clone(),
    );
    assert_eq!(entry.id, ObjectId(5));
    assert_eq!(entry.source_id, ObjectId(6));
    assert_eq!(
        entry.by_default_controller(),
        None,
        "CR 112.1 + CR 113.3b + CR 113.3c: a combat-damage object is neither a spell nor an \
         ability, so neither CR 112.2 nor CR 113.8 gives it a controller"
    );
    let StackEntryKind::CombatDamage { sub_step, .. } = &entry.kind else {
        panic!("kind: expected CombatDamage")
    };
    assert_eq!(*sub_step, CombatDamageSubStep::Regular);
    let StackEntryKind::CombatDamage { assignments, .. } = &entry.kind else {
        panic!("kind: expected CombatDamage")
    };
    assert_eq!(assignments, &expected_assignments);

    for seat in [P0, P1] {
        assert_ne!(
            entry.by_default_controller(),
            Some(seat),
            "an absent controller is not seat {seat:?}'s"
        );
        assert!(
            !controlled_by_other_seat(entry.by_default_controller(), seat),
            "an absent controller is not another seat's either, from seat {seat:?}"
        );
    }

    // PAIRED POSITIVES: the predicate does answer `true` when another seat
    // controls the entry, on a value and on a constructed entry.
    assert!(controlled_by_other_seat(Some(P0), P1));
    assert!(controlled_by_other_seat(
        controlled.by_default_controller(),
        P1
    ));
}

/// V-C1: seat 0 serializes as the number `0`, and absence as an explicit
/// `null`; the key is present both times. Read through `.get()`, never `Value`
/// indexing, because indexing a MISSING key also yields `Value::Null`.
#[test]
fn seat_zero_serializes_as_a_number_and_absence_as_null() {
    let seat_zero = serde_json::to_value(activated_entry(ObjectId(1), ObjectId(2), P0)).unwrap();
    assert_eq!(
        seat_zero
            .as_object()
            .expect("an entry serializes as a JSON object")
            .get("controller"),
        Some(&json!(0)),
        "PlayerId(0) is a seat, not absence"
    );

    let absent = serde_json::to_value(controllerless_entry(ObjectId(5))).unwrap();
    assert_eq!(
        absent
            .as_object()
            .expect("an entry serializes as a JSON object")
            .get("controller"),
        Some(&Value::Null),
        "absence is emitted as an explicit `null`, never as an omitted key"
    );
}

/// V-C2: with the key a controlled payload decodes to its seat; with the key
/// removed, or set to `null`, the same payload decodes to an absent
/// controller.
#[test]
fn an_omitted_or_null_controller_decodes_to_absent() {
    let wire = serde_json::to_value(activated_entry(ObjectId(1), ObjectId(2), P0)).unwrap();
    let keyed: StackEntry =
        serde_json::from_value(wire.clone()).expect("the keyed payload decodes");
    assert_eq!(
        keyed.by_default_controller(),
        Some(PlayerId(0)),
        "reach: the unmutated payload decodes to its seat"
    );

    // No `serde(default)` produces the next two answers: an `Option` field
    // with no serde attribute decodes an omitted key to `None`. Whether that
    // `None` agrees with the entry's kind is the restore gate's question
    // (`PersistedGameState::prepare_for_restore`), not this decoder's.
    let mut omitted = wire.clone();
    assert!(
        omitted
            .as_object_mut()
            .expect("an entry serializes as a JSON object")
            .remove("controller")
            .is_some(),
        "reach: the key was present to remove"
    );
    let decoded: StackEntry = serde_json::from_value(omitted).expect("an omitted key decodes");
    assert_eq!(decoded.by_default_controller(), None);

    let mut null = wire;
    null.as_object_mut()
        .expect("an entry serializes as a JSON object")
        .insert("controller".to_string(), Value::Null);
    let decoded: StackEntry = serde_json::from_value(null).expect("a `null` key decodes");
    assert_eq!(decoded.by_default_controller(), None);
}

/// V-RT1 and V-RT2: each entry round-trips equal with its by-default answer
/// unchanged, and so does a whole `GameState` holding both.
#[test]
fn controller_presence_round_trips_per_entry_and_per_state() {
    let controlled = activated_entry(ObjectId(1), ObjectId(2), P0);
    let absent = controllerless_entry(ObjectId(5));

    for (entry, expected) in [(&controlled, Some(PlayerId(0))), (&absent, None)] {
        let back: StackEntry =
            serde_json::from_value(serde_json::to_value(entry).unwrap()).expect("round-trips");
        assert_eq!(&back, entry, "the entry round-trips equal");
        assert_eq!(back.by_default_controller(), expected);
    }

    let mut state = GameState::new_two_player(42);
    state.stack.push_back(controlled.clone());
    state.stack.push_back(absent.clone());
    let back: GameState = serde_json::from_value(serde_json::to_value(&state).unwrap())
        .expect("a state holding both entries round-trips");
    assert_eq!(back.stack.len(), 2);
    assert_eq!(back.stack[0], controlled);
    assert_eq!(back.stack[0].by_default_controller(), Some(PlayerId(0)));
    assert_eq!(back.stack[1], absent);
    assert_eq!(back.stack[1].by_default_controller(), None);
}

/// V-RT3: the resolution fence captures an absent controller as `None`, emits
/// it as `null`, decodes it back equal and still matches the entry; with the
/// key removed the fence's decoder refuses the payload, which is what keeps a
/// forged omission from comparing equal to a real controllerless capture.
#[test]
fn a_controllerless_fence_capture_round_trips_and_its_omitted_key_is_refused() {
    let controlled = activated_entry(ObjectId(1), ObjectId(2), P0);
    assert_eq!(
        StackResolutionEntryFence::capture(&controlled).controller,
        Some(P0),
        "paired positive: a controlled entry's capture carries its seat"
    );

    let entry = controllerless_entry(ObjectId(5));
    let fence = StackResolutionEntryFence::capture(&entry);
    assert_eq!(fence.controller, None);

    let wire = serde_json::to_value(&fence).unwrap();
    assert_eq!(
        wire.as_object()
            .expect("the fence is a JSON object")
            .get("controller"),
        Some(&Value::Null)
    );
    let back: StackResolutionEntryFence =
        serde_json::from_value(wire.clone()).expect("the captured fence decodes");
    assert_eq!(back, fence);
    assert!(back.matches_captured_entry(&entry));

    let mut omitted = wire;
    assert!(
        omitted
            .as_object_mut()
            .expect("the fence is a JSON object")
            .remove("controller")
            .is_some(),
        "reach: the key was present to remove"
    );
    assert!(
        serde_json::from_value::<StackResolutionEntryFence>(omitted).is_err(),
        "an omitted fence controller must be refused, not decoded as absent"
    );
}

/// `PersistedGameState::prepare_for_restore`'s message for a spell or ability
/// entry with no controller.
const NO_CONTROLLER: &str = "a spell or ability on the stack has no controller";

/// Its message for a departed-stack record of such an entry.
const DEPARTED_NO_CONTROLLER: &str =
    "a spell or ability that left the stack is recorded with no controller";

/// Its message for a resolution fence that captures such an entry.
const FENCE_NO_CONTROLLER: &str =
    "a spell or ability a resolution fence captures has no controller";

/// The cast-undo decode's message (`game::engine_casting`) for an undo that
/// would restore such an entry, carried by the cancel's
/// `EngineError::InvalidAction`.
const CAST_UNDO_NO_CONTROLLER: &str =
    "Cast undo would restore a spell or ability with no controller";

/// Its message for an undo that would restore combat damage on the stack.
const CAST_UNDO_COMBAT_DAMAGE: &str = "Cast undo would restore combat damage on the stack";

/// Its message for an undo that would restore a resolution fence capturing a
/// spell or ability with no controller.
const CAST_UNDO_FENCE_NO_CONTROLLER: &str =
    "Cast undo would restore a fence capturing a spell or ability with no controller";

/// Where the forged entry sits in a persisted state.
#[derive(Clone, Copy, Debug)]
enum Slot {
    /// On the stack.
    Stack,
    /// Popped for resolution.
    Resolving,
    /// A departed spell's record in `departed_stack_spells`.
    DepartedSpell,
    /// A departed activated ability's record in `departed_activated_abilities`.
    DepartedAbility,
}

impl Slot {
    /// The refusal `prepare_for_restore` gives for this slot's entry.
    fn refusal(self) -> &'static str {
        match self {
            Slot::Stack | Slot::Resolving => NO_CONTROLLER,
            Slot::DepartedSpell | Slot::DepartedAbility => DEPARTED_NO_CONTROLLER,
        }
    }
}

/// A builder that shapes a fresh two-player game for one restore case.
type BuildState = fn(&mut GameState);

/// The two decoded shapes of an absent controller (V-C2).
#[derive(Clone, Copy, Debug)]
enum Absence {
    /// The `controller` key removed.
    Omitted,
    /// The `controller` key set to `null`.
    Null,
}

impl Absence {
    /// Gives `entry`, a serialized stack entry, this shape of absent controller.
    fn forge(self, entry: &mut Map<String, Value>) {
        match self {
            Absence::Omitted => {
                entry.remove("controller");
            }
            Absence::Null => {
                entry.insert("controller".to_string(), Value::Null);
            }
        }
    }
}

/// The two persisted forms `PersistedGameState`'s decoder accepts.
#[derive(Clone, Copy, Debug)]
enum Form {
    /// `PersistedGameState::Raw`: the state itself.
    Raw,
    /// `PersistedGameState::capture`: the trusted envelope.
    Trusted,
}

impl Form {
    /// `state`, persisted in this form, as JSON.
    fn persist(self, state: GameState) -> Value {
        let persisted = match self {
            Form::Raw => PersistedGameState::Raw(Box::new(state)),
            Form::Trusted => PersistedGameState::capture(state),
        };
        serde_json::to_value(&persisted).expect("the persisted state serializes")
    }
}

/// A spell on the stack: an instant card in `Zone::Stack` and its entry, which
/// CR 112.2 gives the player who put it there.
fn spell_on_stack(state: &mut GameState) {
    let id = create_object(
        state,
        CardId(9_701),
        P0,
        "Fixture Instant".to_string(),
        Zone::Stack,
    );
    let obj = state.objects.get_mut(&id).expect("the instant exists");
    obj.card_types.core_types.push(CoreType::Instant);
    obj.base_card_types = obj.card_types.clone();
    obj.base_characteristics_initialized = true;
    let card_id = obj.card_id;
    state.stack.push_back(StackEntry::new(
        id,
        id,
        P0,
        StackEntryKind::Spell {
            card_id,
            ability: None,
            casting_variant: CastingVariant::Normal,
            actual_mana_spent: 0,
        },
    ));
}

/// An activated ability on the stack.
fn ability_on_stack(state: &mut GameState) {
    state
        .stack
        .push_back(activated_entry(ObjectId(9_702), ObjectId(1), P0));
}

/// An activated ability popped for resolution. A non-priority prompt keeps the
/// unforged payload restorable: at `Priority`, a resolving entry with no
/// resolution session is refused as `UnsettledPriorityResolution` by
/// `recover_terminal_resolution_rest_on_restore`. As in
/// `combat_damage_stack_object.rs`'s paused-carrier row.
fn ability_being_resolved(state: &mut GameState) {
    state.resolving_stack_entry = Some(activated_entry(ObjectId(9_703), ObjectId(1), P0));
    state.waiting_for = WaitingFor::ScryChoice {
        player: P0,
        cards: vec![],
    };
}

/// A departed spell record (CR 608.2h): an instant's entry and object as they
/// last existed on the stack, kept after it left, the shape
/// `stack::record_departed_stack_spell` writes.
fn departed_spell(state: &mut GameState) {
    let id = create_object(
        state,
        CardId(9_705),
        P0,
        "Fixture Departed Instant".to_string(),
        Zone::Graveyard,
    );
    let obj = state.objects.get_mut(&id).expect("the instant exists");
    obj.card_types.core_types.push(CoreType::Instant);
    obj.base_card_types = obj.card_types.clone();
    obj.base_characteristics_initialized = true;
    let (card_id, incarnation, object) = (obj.card_id, obj.incarnation, Box::new(obj.clone()));
    let entry = StackEntry::new(
        id,
        id,
        P0,
        StackEntryKind::Spell {
            card_id,
            ability: None,
            casting_variant: CastingVariant::Normal,
            actual_mana_spent: 0,
        },
    );
    state.departed_stack_spells.insert(
        id,
        im::HashMap::from_iter([(incarnation, DepartedStackSpell { entry, object })]),
    );
}

/// A departed activated-ability record, keyed by the entry's own id, the shape
/// `stack::record_departed_stack_entry` writes.
fn departed_ability(state: &mut GameState) {
    let entry = activated_entry(ObjectId(9_706), ObjectId(1), P0);
    state.departed_activated_abilities.insert(entry.id, entry);
}

/// The one value of a JSON object that must hold exactly one, as each departed
/// table built above does at each level.
fn only_value(value: &mut Value) -> &mut Value {
    let map = value
        .as_object_mut()
        .expect("a departed table serializes as a JSON object");
    assert_eq!(map.len(), 1, "reach: the table holds the one record built");
    map.values_mut().next().expect("the one record")
}

/// An activated ability on the stack, inside a resolution session that fences it.
fn fenced_ability(state: &mut GameState) {
    fence_ability(state, P0, StackResolutionPolicy::Committed);
}

/// An activated ability controlled by `controller` on the stack, inside a
/// resolution session of `policy` that fences it, with both seats as its
/// representatives.
fn fence_ability(state: &mut GameState, controller: PlayerId, policy: StackResolutionPolicy) {
    state
        .stack
        .push_back(activated_entry(ObjectId(9_704), ObjectId(1), controller));
    let fence =
        StackResolutionEntryFence::capture(state.stack.back().expect("the entry was pushed"));
    state.stack_resolution_session = Some(StackResolutionSession {
        entries: vec![fence],
        cursor: 0,
        representatives: BTreeSet::from([P0, P1]),
        verified_pass_representatives: BTreeSet::new(),
        budget: StackResolutionBudget::Unlimited,
        policy,
        auto_pass_overlay: StackResolutionAutoPassOverlay {
            baseline: BTreeMap::new(),
        },
    });
}

/// A two-player game shaped by `build`, persisted in `form`, as JSON.
fn persisted_wire(form: Form, build: BuildState) -> Value {
    let mut runner = GameScenario::new().build();
    build(runner.state_mut());
    form.persist(runner.state().clone())
}

/// The persisted state's own object. A trusted envelope nests it under `state`
/// and a raw payload is the state itself, the rule `PersistedGameState`'s decoder
/// applies.
fn persisted_state_object(wire: &mut Value) -> &mut Map<String, Value> {
    let state = if wire.get("state").is_some() {
        &mut wire["state"]
    } else {
        wire
    };
    state
        .as_object_mut()
        .expect("a persisted state is a JSON object")
}

/// Decode `wire`, which must succeed, so that serde is not what refuses it, and
/// restore it.
fn restore(wire: Value) -> Result<GameState, PersistedRestoreError> {
    serde_json::from_value::<PersistedGameState>(wire)
        .expect("the payload decodes")
        .into_game_state()
}

/// The persisted-restore row, run once per absence shape on a raw and on a
/// trusted payload. A spell or ability entry whose controller key is omitted or
/// `null` decodes, and `PersistedGameState::prepare_for_restore` then refuses
/// the state with its own `UnsupportedStackObject` message. CR 112.2: "Every
/// spell has a controller." CR 113.8 gives one to every activated or triggered
/// ability on the stack. Each case's unforged payload restores first, so the
/// gate does not refuse everything, and the resolving slot (under the stack's
/// message) and both departed-stack tables (CR 608.2h, under their shared
/// message) are covered beside the stack.
///
/// REVERT-FAILING: make `StackEntry::names_a_controller_if_its_kind_has_one`
/// admit every entry, or drop the resolving slot or either departed table from
/// the entries `prepare_for_restore` checks, and a forged case is no longer
/// refused with its slot's message.
#[test]
fn a_spell_or_ability_with_no_controller_is_refused_at_restore() {
    let cases: [(&str, BuildState, Slot); 5] = [
        ("a spell on the stack", spell_on_stack, Slot::Stack),
        ("an ability on the stack", ability_on_stack, Slot::Stack),
        (
            "an ability being resolved",
            ability_being_resolved,
            Slot::Resolving,
        ),
        ("a departed spell", departed_spell, Slot::DepartedSpell),
        (
            "a departed ability",
            departed_ability,
            Slot::DepartedAbility,
        ),
    ];
    for form in [Form::Raw, Form::Trusted] {
        for (name, build, slot) in cases {
            let wire = persisted_wire(form, build);
            if let Err(error) = restore(wire.clone()) {
                panic!("reach guard ({form:?}, {name}): the unforged payload restores: {error:?}");
            }
            for absence in [Absence::Omitted, Absence::Null] {
                let mut forged = wire.clone();
                let state = persisted_state_object(&mut forged);
                let entry = match slot {
                    Slot::Stack => &mut state["stack"][0],
                    Slot::Resolving => &mut state["resolving_stack_entry"],
                    Slot::DepartedSpell => {
                        &mut only_value(only_value(&mut state["departed_stack_spells"]))["entry"]
                    }
                    Slot::DepartedAbility => only_value(&mut state["departed_activated_abilities"]),
                }
                .as_object_mut()
                .expect("the entry is a JSON object");
                assert_eq!(
                    entry.get("controller"),
                    Some(&json!(0)),
                    "reach ({form:?}, {name}): the entry carries seat 0"
                );
                absence.forge(entry);
                match restore(forged) {
                    Err(PersistedRestoreError::UnsupportedStackObject(message)) => assert_eq!(
                        message,
                        slot.refusal(),
                        "({form:?}, {name}, {absence:?}) refused by the controller gate"
                    ),
                    Err(other) => {
                        panic!(
                            "({form:?}, {name}, {absence:?}) refused for another reason: {other:?}"
                        )
                    }
                    Ok(_) => panic!("({form:?}, {name}, {absence:?}) restored with no controller"),
                }
            }
        }
    }
}

/// D-FENCE-ADMIT's enforcing gate. A resolution session whose fence captures an
/// activated ability, with the fence's own `controller` set to `null`, decodes,
/// because the fence decoder admits `null` (a combat-damage capture's shape),
/// and `prepare_for_restore` refuses it. The unforged session restores first.
#[test]
fn a_resolution_fence_with_no_controller_is_refused_at_restore() {
    for form in [Form::Raw, Form::Trusted] {
        let wire = persisted_wire(form, fenced_ability);
        if let Err(error) = restore(wire.clone()) {
            panic!("reach guard ({form:?}): the unforged session restores: {error:?}");
        }
        let mut forged = wire;
        let fence = persisted_state_object(&mut forged)["stack_resolution_session"]["entries"][0]
            .as_object_mut()
            .expect("the fence is a JSON object");
        assert_eq!(
            fence.get("controller"),
            Some(&json!(0)),
            "reach ({form:?}): the fence captured seat 0"
        );
        fence.insert("controller".to_string(), Value::Null);
        match restore(forged) {
            Err(PersistedRestoreError::UnsupportedStackObject(message)) => assert_eq!(
                message, FENCE_NO_CONTROLLER,
                "({form:?}) refused by the fence gate"
            ),
            Err(other) => panic!("({form:?}) refused for another reason: {other:?}"),
            Ok(_) => panic!("({form:?}) restored a fence with no controller"),
        }
    }
}

/// The id of the entry a forged cast-undo record splices onto the stack.
const SPLICED: ObjectId = ObjectId(9_707);

/// Gray Ogre ({2}{R}, vanilla) cast with manual payment and held at its mana
/// payment, so the open cast carries its undo record, beside three Mountains.
/// Returns the runner and one Mountain, a source for the spliced entry.
fn ogre_awaiting_payment() -> (GameRunner, ObjectId) {
    let mut scenario = GameScenario::new();
    scenario.at_phase(Phase::PreCombatMain);
    let land = scenario.add_basic_land(P0, ManaColor::Red);
    scenario.add_basic_land(P0, ManaColor::Red);
    scenario.add_basic_land(P0, ManaColor::Red);
    let ogre = scenario
        .add_creature_to_hand(P0, "Gray Ogre", 2, 2)
        .with_mana_cost(ManaCost::Cost {
            shards: vec![ManaCostShard::Red],
            generic: 2,
        })
        .id();
    let mut runner = scenario.build();
    let card_id = runner.state().objects[&ogre].card_id;
    runner
        .act(GameAction::CastSpell {
            object_id: ogre,
            card_id,
            targets: vec![],
            payment_mode: CastPaymentMode::Manual,
        })
        .expect("the cast is announced");
    assert!(
        matches!(runner.state().waiting_for, WaitingFor::ManaPayment { .. }),
        "reach: the cast waits on its mana payment, got {:?}",
        runner.state().waiting_for
    );
    (runner, land)
}

/// Forges the persisted cast's undo record into `undo`, flagged as a cast that
/// changed a cost, so the cancel replays it.
fn forge_cast_undo_edits(wire: &mut Value, undo: Value) {
    let reversal = persisted_state_object(wire)
        .get_mut("spell_cast_reversal")
        .and_then(Value::as_object_mut)
        .expect("reach: the open cast carries its undo record");
    reversal.insert("cost_mutations".to_string(), Value::Bool(true));
    reversal.insert("undo".to_string(), undo);
}

/// One splice that inserts `entry` at the bottom of the stack.
fn splice_at_bottom(entry: Value) -> Value {
    json!({ "Splice": { "path": ["stack"], "index": 0, "remove": 0, "insert": [entry] } })
}

/// An undo record of one `Value` edit, which installs `table` as the departed
/// activated-ability table.
fn install_departed_abilities(table: Value) -> Value {
    json!([{ "Value": { "path": ["departed_activated_abilities"], "before": table } }])
}

/// Forges the undo record into one splice of `entry` (`splice_at_bottom`).
fn forge_cast_undo(wire: &mut Value, entry: Value) {
    forge_cast_undo_edits(wire, json!([splice_at_bottom(entry)]));
}

/// Restores `wire`, which must succeed because the restore installs the undo
/// record unread, then cancels the cast, which must be refused with `message`.
/// No stack entry is then without a controller, and none is combat damage, and
/// no open fence lacks a controller.
fn cancel_is_refused(wire: Value, message: &str, case: &str) {
    let mut runner = GameRunner::from_state(restore(wire).unwrap_or_else(|error| {
        panic!("({case}) the restore installs the record unread: {error:?}")
    }));
    match runner.act(GameAction::CancelCast) {
        Err(EngineError::InvalidAction(refusal)) => {
            assert_eq!(refusal, message, "({case}) refused by its cast-undo gate")
        }
        Err(other) => panic!("({case}) refused for another reason: {other:?}"),
        Ok(_) => panic!("({case}) the cancel installed the forged state"),
    }
    let state = runner.state();
    assert!(
        state
            .stack
            .iter()
            .all(|entry| entry.by_default_controller().is_some()),
        "({case}) no entry without a controller is on the stack"
    );
    assert!(
        state
            .stack
            .iter()
            .all(|entry| !matches!(entry.kind, StackEntryKind::CombatDamage { .. })),
        "({case}) no combat-damage entry is on the stack"
    );
    assert!(
        state
            .stack_resolution_session
            .as_ref()
            .is_none_or(|session| session
                .entries
                .iter()
                .all(|fence| fence.controller.is_some())),
        "({case}) no fence without a controller is open"
    );
}

/// The cast-undo row, on a raw and on a trusted payload. An open cast's undo
/// record is the serialized state edits that canceling the cast replays to
/// reverse its payments (CR 734.1: "any payments already made are canceled"),
/// and `prepare_for_restore` checks the state, not the edits it carries. A
/// record forged to splice an activated ability with no controller onto the
/// stack therefore restores, and the cancel is refused with the cast-undo
/// decode's own message, leaving no entry without a controller on the stack.
/// CR 113.8 gives every activated or triggered ability on the stack a
/// controller. The paired positive splices the same entry with its controller,
/// and the cancel puts it on the stack. The same holds for a departed
/// activated-ability record (CR 608.2h) that the undo would install, and a
/// combat-damage entry is refused as the restore refuses one.
///
/// REVERT-FAILING: delete the controller check in `engine_casting`'s
/// `restore_sparse_cast_fields`, drop the departed populations from it, delete
/// its combat-damage check, or make
/// `StackEntry::names_a_controller_if_its_kind_has_one` admit every entry, and
/// a forged cancel is accepted.
#[test]
fn a_cast_undo_cannot_restore_a_spell_or_ability_with_no_controller() {
    for form in [Form::Raw, Form::Trusted] {
        let (runner, land) = ogre_awaiting_payment();
        let wire = form.persist(runner.state().clone());
        let entry =
            serde_json::to_value(activated_entry(SPLICED, land, P0)).expect("the entry serializes");
        assert_eq!(
            entry.get("controller"),
            Some(&json!(0)),
            "reach ({form:?}): the spliced entry carries seat 0"
        );

        let mut kept = wire.clone();
        forge_cast_undo(&mut kept, entry.clone());
        let mut runner = GameRunner::from_state(restore(kept).unwrap_or_else(|error| {
            panic!("reach guard ({form:?}): the record with a controller restores: {error:?}")
        }));
        if let Err(error) = runner.act(GameAction::CancelCast) {
            panic!("reach guard ({form:?}): the cancel replays the splice: {error:?}");
        }
        assert!(
            runner
                .state()
                .stack
                .iter()
                .any(|entry| entry.id == SPLICED && entry.by_default_controller() == Some(P0)),
            "reach ({form:?}): the cancel spliced the entry, with its controller, onto the stack"
        );

        for absence in [Absence::Omitted, Absence::Null] {
            let mut forged_entry = entry.clone();
            absence.forge(
                forged_entry
                    .as_object_mut()
                    .expect("the entry is a JSON object"),
            );
            let mut forged = wire.clone();
            forge_cast_undo(&mut forged, forged_entry);
            cancel_is_refused(
                forged,
                CAST_UNDO_NO_CONTROLLER,
                &format!("{form:?}, {absence:?}"),
            );
        }

        // M1: a combat-damage entry, which names no controller and so passes the
        // controller predicate, is refused as the restore refuses one: no build
        // before the one that pushes combat damage can resolve it.
        let damage = serde_json::to_value(StackEntry::combat_damage(
            SPLICED,
            land,
            CombatDamageSubStep::Regular,
            Vec::new(),
        ))
        .expect("the entry serializes");
        let mut forged = wire.clone();
        forge_cast_undo(&mut forged, damage);
        cancel_is_refused(
            forged,
            CAST_UNDO_COMBAT_DAMAGE,
            &format!("{form:?}, combat damage"),
        );

        // Review round 4's F2: the departed population. One `Value` edit installs
        // a departed activated-ability table whose one record has seat 0, and the
        // cancel installs it; with that record's controller absent, the cancel is
        // refused by the same check.
        let mut departed_wire = persisted_wire(form, departed_ability);
        let table =
            persisted_state_object(&mut departed_wire)["departed_activated_abilities"].clone();
        let mut kept = wire.clone();
        forge_cast_undo_edits(&mut kept, install_departed_abilities(table.clone()));
        let mut runner = GameRunner::from_state(restore(kept).unwrap_or_else(|error| {
            panic!(
                "reach guard ({form:?}): the departed record with a controller restores: {error:?}"
            )
        }));
        if let Err(error) = runner.act(GameAction::CancelCast) {
            panic!("reach guard ({form:?}): the cancel installs the departed record: {error:?}");
        }
        assert!(
            runner
                .state()
                .departed_activated_abilities
                .get(&ObjectId(9_706))
                .is_some_and(|entry| entry.by_default_controller() == Some(P0)),
            "reach ({form:?}): the cancel installed the departed record, with its controller"
        );
        for absence in [Absence::Omitted, Absence::Null] {
            let mut forged_table = table.clone();
            absence.forge(
                only_value(&mut forged_table)
                    .as_object_mut()
                    .expect("the record is a JSON object"),
            );
            let mut forged = wire.clone();
            forge_cast_undo_edits(&mut forged, install_departed_abilities(forged_table));
            cancel_is_refused(
                forged,
                CAST_UNDO_NO_CONTROLLER,
                &format!("{form:?}, departed, {absence:?}"),
            );
        }
    }
}

/// A fenced activated ability as the undo record would install it: the entry
/// and the resolution session that fences it, both serialized from a
/// two-player state. The ability is seat 1's and the session rechecks, so the
/// cancel's own action boundary keeps the session rather than consuming it:
/// with seat 0 holding priority over an opponent's entry, no standing pass and
/// no verified pass, `stack_resolution_session_priority_decision` pauses and
/// retains it. A committed session over seat 0's own entry would instead
/// resolve that entry at the same boundary and then be torn down, so the
/// cancel could not be observed to have installed it.
fn fenced_ability_wire() -> (Value, Value) {
    let mut scratch = GameScenario::new().build();
    fence_ability(
        scratch.state_mut(),
        P1,
        StackResolutionPolicy::RecheckNoMeaningfulPriorityAction,
    );
    let state = scratch.state();
    (
        serde_json::to_value(state.stack.back().expect("the fenced entry"))
            .expect("the entry serializes"),
        serde_json::to_value(
            state
                .stack_resolution_session
                .as_ref()
                .expect("the session is open"),
        )
        .expect("the session serializes"),
    )
}

/// The cast-undo fence row (m2), on a raw and on a trusted payload. The undo
/// record is forged to splice an activated ability onto the stack and to
/// install a resolution session fencing it (a `Value` edit at
/// `stack_resolution_session`). With the fence's controller kept, the cancel is
/// accepted and both are installed; with it `null`, the cancel is refused by
/// the fence check the restore applies (D-FENCE-ADMIT). The omitted-key shape is
/// not repeated: `restore_sparse_cast_fields` decodes the rebuilt state with the
/// same fence decoder the restore uses, which refuses a fence with no
/// `controller` key (3-ii-a's leg 4b, for the bare type) before this check runs,
/// as `Invalid cast undo state: …`.
///
/// REVERT-FAILING: delete the fence check in `engine_casting`'s
/// `restore_sparse_cast_fields`, or make
/// `GameState::resolution_fences_name_a_controller_if_their_kind_has_one` admit
/// every fence, and the forged cancel is accepted.
#[test]
fn a_cast_undo_cannot_restore_a_fence_with_no_controller() {
    for form in [Form::Raw, Form::Trusted] {
        let (runner, _) = ogre_awaiting_payment();
        let wire = form.persist(runner.state().clone());
        let (entry, session) = fenced_ability_wire();
        assert_eq!(
            session["entries"][0]["controller"],
            json!(1),
            "reach ({form:?}): the fence captured seat 1"
        );
        let edits = |session: Value| {
            json!([
                splice_at_bottom(entry.clone()),
                { "Value": { "path": ["stack_resolution_session"], "before": session } },
            ])
        };

        let mut kept = wire.clone();
        forge_cast_undo_edits(&mut kept, edits(session.clone()));
        let mut runner = GameRunner::from_state(restore(kept).unwrap_or_else(|error| {
            panic!(
                "reach guard ({form:?}): the record with a fenced controller restores: {error:?}"
            )
        }));
        if let Err(error) = runner.act(GameAction::CancelCast) {
            panic!("reach guard ({form:?}): the cancel installs the fenced session: {error:?}");
        }
        assert!(
            runner
                .state()
                .stack_resolution_session
                .as_ref()
                .is_some_and(|session| session.entries.len() == 1),
            "reach ({form:?}): the cancel installed the fenced session, and its boundary kept it"
        );
        assert!(
            runner.state().stack.back().is_some_and(
                |top| top.id == ObjectId(9_704) && top.by_default_controller() == Some(P1)
            ),
            "reach ({form:?}): the fenced entry is the stack's top, unresolved"
        );

        let mut forged_session = session;
        forged_session["entries"][0]["controller"] = Value::Null;
        let mut forged = wire.clone();
        forge_cast_undo_edits(&mut forged, edits(forged_session));
        cancel_is_refused(
            forged,
            CAST_UNDO_FENCE_NO_CONTROLLER,
            &format!("{form:?}, null fence"),
        );
    }
}

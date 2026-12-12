//! An absent by-default controller (CR 112.2, CR 113.8) on a stack entry:
//! `StackEntry::combat_damage` is the constructor that writes it, and the
//! entry's wire form, its decode, a whole-state round trip and the resolution
//! fence's capture each keep it apart from every seat.

use engine::types::ability::{Effect, ResolvedAbility};
use engine::types::game_state::{
    controlled_by_other_seat, AssignedCombatDamage, AssignedDamageRecipient, CombatDamageSubStep,
    GameState, StackEntry, StackEntryKind, StackResolutionEntryFence,
};
use engine::types::identifiers::{ObjectId, ObjectIncarnationRef};
use engine::types::player::PlayerId;
use serde_json::{json, Value};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

/// The seat inside every controlled entry's `ResolvedAbility`, held fixed so
/// the entry's own seat is the only seat that varies between entries.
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

/// One frozen assignment, so a dropped or reordered payload is visible.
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
    // `None` agrees with the entry's kind is the phase-4 restore gate's
    // question, not this decoder's.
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

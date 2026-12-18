//! The scenario snapshot's absence spelling (phase 3-ii-c): a stack entry with
//! no by-default controller, built by `StackEntry::combat_damage`, is described
//! with `ABSENT_CONTROLLER_LABEL`, and a controlled entry on the same stack with
//! its seat. The other three spellings are asserted in their own crates' test
//! modules: `phase-llm/src/render/game.rs`, `phase-llm/src/game_decision.rs` and
//! `manabrew-compat/src/lib.rs`.

use engine::game::scenario::GameRunner;
use engine::game::zones::create_object;
use engine::types::ability::{Effect, ResolvedAbility};
use engine::types::game_state::{
    CombatDamageSubStep, GameState, StackEntry, StackEntryKind, ABSENT_CONTROLLER_LABEL,
};
use engine::types::identifiers::{CardId, ObjectId};
use engine::types::player::PlayerId;
use engine::types::zones::Zone;

/// `GameRunner::snapshot` describes each stack entry as its source object's
/// name (or `Unknown(<id>)` when the state holds no such object) and a
/// parenthetical: `by P<n>` for a controlled entry, and `ABSENT_CONTROLLER_LABEL`
/// for an entry with no by-default controller. Both sources here are named
/// objects, so each description is asserted in full.
#[test]
fn scenario_snapshot_labels_a_controllerless_entry() {
    let mut state = GameState::new_two_player(42);
    let controlled_source = create_object(
        &mut state,
        CardId(1),
        PlayerId(1),
        "Controlled Source".to_string(),
        Zone::Battlefield,
    );
    let combat_source = create_object(
        &mut state,
        CardId(2),
        PlayerId(0),
        "Combat Source".to_string(),
        Zone::Battlefield,
    );
    state.stack.push_back(StackEntry::new(
        ObjectId(100),
        controlled_source,
        PlayerId(1),
        StackEntryKind::ActivatedAbility {
            source_id: controlled_source,
            ability: Box::new(ResolvedAbility::new(
                Effect::NoOp,
                Vec::new(),
                controlled_source,
                PlayerId(1),
            )),
        },
    ));
    state.stack.push_back(StackEntry::combat_damage(
        ObjectId(101),
        combat_source,
        CombatDamageSubStep::Regular,
        Vec::new(),
    ));

    let snapshot = GameRunner::from_state(state).snapshot();
    let [controlled, controllerless] = snapshot.stack.as_slice() else {
        panic!(
            "reach: the snapshot must describe both stack entries, got {:?}",
            snapshot.stack
        );
    };
    assert_eq!(
        controlled.description, "Controlled Source (by P1)",
        "reach guard: a controlled entry on the same stack is described with its seat"
    );
    assert_eq!(
        controllerless.description,
        format!("Combat Source ({ABSENT_CONTROLLER_LABEL})"),
        "an entry with no by-default controller is described with the absence \
         label as its whole parenthetical"
    );
}

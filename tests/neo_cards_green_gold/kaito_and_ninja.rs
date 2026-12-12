use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn stalker_ignores_nonplus_counters_and_rechecks_its_recipient() {
    let p = Player::P0;
    let mut game = scenario(p);
    let stalker = put(&mut game, p, "Coiling Stalker", Zone::Battlefield);
    let shield = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let plus = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(shield, CounterKind::Shield, 1);
    game.add_counter(plus, CounterKind::PlusOne, 1);
    let hit = DamageEvent {
        preventable: true,
        source: game.damage_source(stalker),
        target: Target::Player(p.other()),
        amount: 2,
        combat: true,
    };
    game.apply_damage_batch(&[hit]);
    game.prepare_triggers();
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    reject(&mut game, target(plus));
    reject(&mut game, target(other));
    act(&mut game, target(shield));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let checkpoint = game.snapshot();
    game.add_counter(shield, CounterKind::PlusOne, 1);
    settle(&mut game);
    assert_eq!(game.counter_count(shield, CounterKind::PlusOne), 1);
    game.restore(&checkpoint).unwrap();
    settle(&mut game);
    assert_eq!(game.counter_count(shield, CounterKind::PlusOne), 1);
}

#[test]
fn kaito_makes_a_ninja_and_phases_out_at_the_end_of_his_entry_turn() {
    let p = Player::P1;
    let mut game = scenario(p);
    let walker = put(&mut game, p, "Kaito Shizuki", Zone::Hand);
    cast(&mut game, walker, None);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: walker,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(
        game.state
            .objects
            .iter()
            .any(|o| o.card == Card(7494) && o.controller == p && o.zone == Zone::Battlefield)
    );
    game.state.step = Step::Main2;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::PhasedOut);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
}

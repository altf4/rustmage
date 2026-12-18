//! Power conditions, exact durations and the final reprinted THB cards.
use crate::flows::start_step;
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const D: Player = Player::P1;
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn furious_rise_rechecks_four_power_then_replaces_the_previous_play_permission() {
    let mut g = scenario(P);
    let rise = put(&mut g, P, "Furious Rise", Zone::Hand);
    cast(&mut g, rise, None);
    settle(&mut g);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, P, "Mountain", Zone::Library);
    start_step(&mut g, Step::End);
    assert!(g.state.stack.is_empty());
    g.add_counter(giant, CounterKind::PlusOne, 1);
    let mut away = g.clone();
    away.state.active = D;
    start_step(&mut away, Step::End);
    assert!(away.state.stack.is_empty());
    start_step(&mut g, Step::End);
    let mut weak = g.clone();
    weak.remove_all_counters(giant);
    settle(&mut weak);
    assert_eq!(weak.object_view(land).zone, Zone::Library);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    reject(&mut g, Action::PlayLand { card: land });
    g.state.turn += 1;
    start_step(&mut g, Step::Main1);
    let mut play = g.clone();
    branch(&mut play, Action::PlayLand { card: land });
    assert_eq!(play.object_view(land).zone, Zone::Battlefield);
    let newest = put(&mut g, P, "Bear Cub", Zone::Library);
    start_step(&mut g, Step::End);
    settle(&mut g);
    assert_eq!(g.object_view(newest).zone, Zone::Exile);
    g.move_object(rise, Zone::Graveyard);
    g.state.turn += 1;
    start_step(&mut g, Step::Main1);
    reject(&mut g, Action::PlayLand { card: land });
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 1];
    branch(&mut g, Action::AnnounceExile { card: newest });
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(newest).zone, Zone::Battlefield);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
}

#[test]
fn training_draws_and_gives_another_creature_enough_power_to_trigger_hornbeetle() {
    let mut g = scenario(P);
    let beetle = put(&mut g, P, "Nessian Hornbeetle", Zone::Battlefield);
    assert_eq!(stats(&g, beetle), (2, 2));
    g.add_counter(beetle, CounterKind::PlusOne, 2);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, D, "Voracious Typhon", Zone::Battlefield);
    let mut alone = g.clone();
    start_step(&mut alone, Step::BeginCombat);
    assert!(alone.state.stack.is_empty());
    let aura = put(&mut g, P, "Setessan Training", Zone::Hand);
    branch(&mut g, Action::AnnounceCast { card: aura });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    aim(&mut g, Target::Card(giant));
    pay(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.hand_count(P), 0);
    assert_eq!(stats(&g, giant), (4, 3));
    assert!(g.keywords(giant).contains(Keywords::TRAMPLE));
    settle(&mut g);
    assert_eq!(g.hand_count(P), 1);
    let mut away = g.clone();
    away.state.active = D;
    start_step(&mut away, Step::BeginCombat);
    assert!(away.state.stack.is_empty());
    start_step(&mut g, Step::BeginCombat);
    assert_eq!(g.state.stack.len(), 1);
    let mut lost = g.clone();
    lost.move_object(aura, Zone::Graveyard);
    settle(&mut lost);
    assert_eq!(stats(&lost, giant), (3, 3));
    assert!(!lost.keywords(giant).contains(Keywords::TRAMPLE));
    assert_eq!(lost.counter_count(beetle, CounterKind::PlusOne), 2);
    settle(&mut g);
    assert_eq!(g.counter_count(beetle, CounterKind::PlusOne), 3);
    g.change_controller(g.object_ref(giant), D);
    g.state_based_actions();
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn terror_grants_double_strike_only_to_the_creatures_present_at_resolution() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, D, "Grizzly Bears", Zone::Battlefield);
    let dragon = put(&mut g, P, "Terror of Mount Velus", Zone::Hand);
    cast(&mut g, dragon, None);
    pass_pair(&mut g);
    assert_eq!(stats(&g, dragon), (5, 5));
    assert!(
        g.keywords(dragon)
            .contains(Keywords::FLYING.union(Keywords::DOUBLE_STRIKE))
    );
    assert!(!g.keywords(bear).contains(Keywords::DOUBLE_STRIKE));
    let before = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    settle(&mut g);
    let after = put(&mut g, P, "Moss Viper", Zone::Battlefield);
    for (card, expected) in [(bear, true), (before, true), (enemy, false), (after, false)] {
        assert_eq!(g.keywords(card).contains(Keywords::DOUBLE_STRIKE), expected);
    }
    let mut cleanup = g.clone();
    cleanup.finish_cleanup();
    assert!(!cleanup.keywords(bear).contains(Keywords::DOUBLE_STRIKE));
    assert!(cleanup.keywords(dragon).contains(Keywords::DOUBLE_STRIKE));
    start_step(&mut g, Step::BeginCombat);
    pass_pair(&mut g);
    reject(&mut g, Action::Attack { card: dragon });
    branch(&mut g, Action::Attack { card: bear });
    act(&mut g, Action::FinishAttackers);
    pass_pair(&mut g);
    act(&mut g, Action::FinishBlockers);
    pass_pair(&mut g);
    assert_eq!(g.state.step, Step::FirstStrikeDamage);
    assert_eq!(g.state.players[D.index()].life, 18);
    pass_pair(&mut g);
    assert_eq!(g.state.step, Step::CombatDamage);
    assert_eq!(g.state.players[D.index()].life, 16);
}

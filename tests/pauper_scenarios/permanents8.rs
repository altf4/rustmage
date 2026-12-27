//! Legacy counters retain their own kind and placement timing.
use super::permanents::{activate, play};
use crate::flows::{apply_raw_and_index, choose_targets, start_step};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn spirit_shackle_changes_toughness_only_when_the_bearer_becomes_tapped() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Shivan Dragon", Zone::Battlefield);
    let tapper = put(&mut g, P, "Tyrant's Machine", Zone::Battlefield);
    let other = put(&mut g, P, "Tyrant's Machine", Zone::Battlefield);
    let aura = play(&mut g, "Spirit Shackle", Some(Target::Card(unit)));
    activate(&mut g, tapper, 0, Some(Target::Card(unit)));
    assert_eq!(g.counter_count(unit, CounterKind::ZeroMinusTwo), 1);
    assert_eq!(stats(&g, unit), (5, 3));
    activate(&mut g, other, 0, Some(Target::Card(unit)));
    assert_eq!(g.counter_count(unit, CounterKind::ZeroMinusTwo), 1);
    g.untap_active_player();
    activate(&mut g, tapper, 0, Some(Target::Card(unit)));
    assert_eq!(stats(&g, unit), (5, 1));
    g.move_object(aura, Zone::Graveyard);
    assert_eq!(g.counter_count(unit, CounterKind::ZeroMinusTwo), 2);
    assert_eq!(stats(&g, unit), (5, 1));
}
#[test]
fn serrated_arrows_removes_each_arrowhead_as_a_cost_and_rechecks_empty_upkeep() {
    let mut g = scenario(P);
    let unit = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    let card = play(&mut g, "Serrated Arrows", None);
    assert_eq!(g.counter_count(card, CounterKind::Arrowhead), 3);
    let fire = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::of(CounterKind::Arrowhead, 1),
    };
    for shots in 1..=3 {
        start_step(&mut g, Step::Upkeep);
        assert!(g.state.stack.is_empty());
        apply_raw_and_index(&mut g, fire.clone());
        choose_targets(&mut g, &[Target::Card(unit)]);
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        assert_eq!(g.counter_count(card, CounterKind::Arrowhead), 3 - shots);
        assert_eq!(g.counter_count(unit, CounterKind::MinusOne), shots - 1);
        settle(&mut g);
        assert_eq!(g.counter_count(unit, CounterKind::MinusOne), shots);
        g.untap_active_player();
    }
    assert_eq!(stats(&g, unit), (2, 2));
    reject(&mut g, fire);
    g.state.active = Q;
    start_step(&mut g, Step::Upkeep);
    settle(&mut g);
    assert!(g.on_battlefield(card));
    g.state.active = P;
    start_step(&mut g, Step::Upkeep);
    assert!(!g.state.stack.is_empty());
    let mut refilled = g.clone();
    refilled.add_counter(card, CounterKind::Arrowhead, 1);
    settle(&mut refilled);
    assert!(refilled.on_battlefield(card));
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
}

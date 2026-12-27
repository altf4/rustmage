//! Counter placement as an activation cost and asymmetric power/toughness counters.
use crate::flows::apply_raw_and_index;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn activate(card: CardId, ability: u16, target: Option<Target>) -> Action {
    Action::Activate {
        card,
        ability,
        target,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}
fn green(card: CardId) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0, 0, 0, 0, 1, 0],
    }
}
fn untap(g: &mut Game, card: CardId) {
    apply_raw_and_index(g, activate(card, 1, None));
    assert_eq!(g.counter_count(card, CounterKind::MinusOne), 1);
    assert!(g.object_view(card).tapped);
    settle(g);
    assert!(!g.object_view(card).tapped);
}

#[test]
fn the_druid_can_untap_then_pay_a_lethal_counter() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Devoted Druid", Zone::Battlefield);
    g.state.players[0].mana = [0; 6];
    apply_raw_and_index(&mut g, green(card));
    untap(&mut g, card);
    assert_eq!(
        g.stats(card),
        Stats {
            power: -1,
            toughness: 1
        }
    );
    apply_raw_and_index(&mut g, green(card));
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 2, 0]);
    apply_raw_and_index(&mut g, activate(card, 1, None));
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(card, Zone::Battlefield);
    g.state.objects[card as usize].tapped = true;
    settle(&mut g);
    assert!(g.object_view(card).tapped);
}

#[test]
fn the_wretch_restricts_the_discard_ability_to_its_controllers_turn() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Cinderhaze Wretch", Zone::Battlefield);
    let first = put(&mut g, Q, "Bear Cub", Zone::Hand);
    put(&mut g, Q, "Forest", Zone::Hand);
    let discard = activate(card, 0, Some(Target::Player(Q)));
    apply_raw_and_index(&mut g, discard.clone());
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.actor(), Some(Q));
    act(&mut g, Action::Discard { card: first });
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    g.state.active = Q;
    untap(&mut g, card);
    g.state.priority = P;
    reject(&mut g, discard);
}

#[test]
fn the_medic_untaps_by_paying_a_counter_and_can_shield_two_recipients() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Barrenton Medic", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    for target in [Target::Player(P), Target::Card(bear)] {
        if g.object_view(card).tapped {
            untap(&mut g, card);
        }
        apply_raw_and_index(&mut g, activate(card, 0, Some(target)));
        settle(&mut g);
        assert!(g.object_view(card).tapped);
    }
    for target in [Target::Player(P), Target::Card(bear)] {
        let damage = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, damage, Some(target));
        settle(&mut g);
    }
    assert_eq!(g.state.players[0].life, 19);
    assert_eq!(g.object_view(bear).damage, 1);
    assert!(g.on_battlefield(bear));
}

#[test]
fn roots_can_fund_a_spell_with_the_lethal_fifth_counter() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Wall of Roots", Zone::Battlefield);
    assert_eq!(g.keywords(source), Keywords::DEFENDER);
    g.state.objects[source as usize].summoning_sick = true;
    g.state.players[0].mana = [0; 6];
    let mut direct = g.clone();
    apply_raw_and_index(&mut direct, green(source));
    assert_eq!(direct.state.players[0].mana, [0, 0, 0, 0, 1, 0]);
    assert_eq!(
        direct.stats(source),
        Stats {
            power: 0,
            toughness: 4
        }
    );
    assert!(!direct.object_view(source).tapped);
    reject(&mut direct, green(source));

    g.set_counters(source, Counters::of(CounterKind::ZeroMinusOne, 4));
    let card = put(&mut g, P, "Llanowar Elves", Zone::Hand);
    // Counter costs are activated at priority before announcing the spell.
    reject(&mut g, Action::AnnounceCast { card });
    apply_raw_and_index(&mut g, green(source));
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 1, 0]);
    apply_raw_and_index(&mut g, Action::AnnounceCast { card });
    pay(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    settle(&mut g);
    assert!(g.on_battlefield(card));
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn the_thrull_places_a_single_distinct_power_and_toughness_counter() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Armor Thrull", Zone::Battlefield);
    let target = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.set_counters(target, Counters::of(CounterKind::MinusOne, 1));
    apply_raw_and_index(&mut g, activate(source, 0, Some(Target::Card(target))));
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(
        g.stats(target),
        Stats {
            power: 2,
            toughness: 3
        }
    );
    assert_eq!(g.counter_count(target, CounterKind::MinusOne), 1);
    assert_eq!(g.counter_count(target, CounterKind::PlusOnePlusTwo), 1);
}

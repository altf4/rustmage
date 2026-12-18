//! Printed alternative costs, entering counters and power measured after entry.
use crate::support::*;
use crate::thb::{aim, branch, escape_action, pay_escape};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P1;

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn each_green_escape_pays_the_exact_other_cards_and_adds_only_its_escape_counters() {
    for (name, base, generic, green, count, added) in [
        ("Chainweb Aracnir", (1, 2), 3, 2, 4, 3),
        ("Loathsome Chimera", (4, 1), 4, 1, 3, 1),
        ("Voracious Typhon", (4, 4), 5, 2, 4, 3),
    ] {
        let mut g = scenario(P);
        let creature = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, creature, None);
        settle(&mut g);
        assert_eq!(stats(&g, creature), base, "{name}");
        assert_eq!(g.counter_count(creature, CounterKind::PlusOne), 0);
        assert!(!g.object_view(creature).escaped);
        g.move_object(creature, Zone::Graveyard);
        let route = escape_action(&g, creature, None);
        let mut fuel: Vec<_> = (1..count)
            .map(|_| put(&mut g, P, "Forest", Zone::Graveyard))
            .collect();
        put(&mut g, P.other(), "Forest", Zone::Graveyard);
        reject(&mut g, route.clone());
        fuel.push(put(&mut g, P, "Island", Zone::Graveyard));
        g.state.players[P.index()].mana = [0, 0, 0, 0, green - 1, generic + 1];
        reject(&mut g, route.clone());
        g.state.players[P.index()].mana = [0, 0, 0, 0, green, generic];
        branch(&mut g, route);
        pay_escape(&mut g, &fuel);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        for id in fuel {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
        settle(&mut g);
        assert!(g.object_view(creature).escaped);
        assert_eq!(
            g.counter_count(creature, CounterKind::PlusOne),
            added,
            "{name}"
        );
        assert_eq!(
            stats(&g, creature),
            (base.0 + i128::from(added), base.1 + i128::from(added))
        );
        g.move_object(creature, Zone::Graveyard);
        assert!(!g.object_view(creature).escaped);
        let again = escape_action(&g, creature, None);
        reject(&mut g, again);
    }
}

#[test]
fn chainweb_must_target_an_opposing_flyer_and_uses_current_or_last_power() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Serra Angel", Zone::Battlefield);
    let landbound = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    let flyer = put(&mut g, P.other(), "Serra Angel", Zone::Battlefield);
    let spider = put(&mut g, P, "Chainweb Aracnir", Zone::Hand);
    cast(&mut g, spider, None);
    resolve(&mut g);
    assert!(g.keywords(spider).contains(Keywords::REACH));
    reject(&mut g, Action::FinishTargets);
    for id in [own, landbound] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    aim(&mut g, Target::Card(flyer));
    let mut small = g.clone();
    settle(&mut small);
    assert_eq!(small.object_view(flyer).damage, 1);
    let gift = put(&mut g, P, "Gift of Strength", Zone::Hand);
    cast(&mut g, gift, Some(Target::Card(spider)));
    resolve(&mut g);
    assert_eq!(stats(&g, spider), (4, 5));
    let mut left = g.clone();
    left.move_object(spider, Zone::Graveyard);
    left.move_object(spider, Zone::Hand);
    assert_eq!(stats(&left, spider), (1, 2));
    for game in [&mut g, &mut left] {
        settle(game);
        assert_eq!(game.object_view(flyer).zone, Zone::Graveyard);
    }
}

#[test]
fn renata_counts_her_own_symbols_only_in_play_and_adds_to_escape_counters() {
    let mut g = scenario(P);
    let altar = put(&mut g, P, "Altar of the Pantheon", Zone::Battlefield);
    let renata = put(&mut g, P, "Renata, Called to the Hunt", Zone::Hand);
    assert_eq!(stats(&g, renata), (1, 3));
    cast(&mut g, renata, None);
    assert_eq!(stats(&g, renata), (1, 3));
    settle(&mut g);
    assert_eq!(stats(&g, renata), (3, 3));
    assert_eq!(g.counter_count(renata, CounterKind::PlusOne), 0);
    let victim = put(&mut g, P.other(), "Bear Cub", Zone::Hand);
    g.state.priority = P.other();
    g.state.active = P.other();
    cast(&mut g, victim, None);
    settle(&mut g);
    assert_eq!(g.counter_count(victim, CounterKind::PlusOne), 0);
    g.state.priority = P;
    g.state.active = P;
    let typhon = put(&mut g, P, "Voracious Typhon", Zone::Graveyard);
    let fuel = [(); 4].map(|_| put(&mut g, P, "Forest", Zone::Graveyard));
    let action = escape_action(&g, typhon, None);
    branch(&mut g, action);
    pay_escape(&mut g, &fuel);
    settle(&mut g);
    assert_eq!(g.counter_count(typhon, CounterKind::PlusOne), 4);
    assert_eq!(stats(&g, typhon), (8, 8));
    assert_eq!(stats(&g, renata), (5, 3));
    g.move_object(altar, Zone::Graveyard);
    assert_eq!(stats(&g, renata), (4, 3));
    g.move_object(renata, Zone::Graveyard);
    assert_eq!(stats(&g, renata), (2, 3));
}

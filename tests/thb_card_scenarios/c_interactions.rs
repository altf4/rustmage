//! Cross-card checks at the boundaries of green devotion, mana replacement and library choices.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P1;
fn mana(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        production,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

#[test]
fn renata_checks_devotion_before_nylea_contributes_her_symbol() {
    for already_five in [false, true] {
        let mut g = scenario(P);
        let renata = put(&mut g, P, "Renata, Called to the Hunt", Zone::Battlefield);
        let altar = put(&mut g, P, "Altar of the Pantheon", Zone::Battlefield);
        let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        if already_five {
            put(&mut g, P, "Moss Viper", Zone::Battlefield);
        }
        let god = put(&mut g, P, "Nylea, Keen-Eyed", Zone::Hand);
        cast(&mut g, god, None);
        settle(&mut g);
        let counter = u64::from(already_five);
        assert!(g.is_creature(god));
        assert_eq!(g.counter_count(god, CounterKind::PlusOne), counter);
        assert_eq!(stats(&g, renata), (5 + i128::from(counter), 3));
        g.move_object(bear, Zone::Exile);
        g.move_object(altar, Zone::Exile);
        assert!(!g.is_creature(god));
        assert_eq!(g.counter_count(god, CounterKind::PlusOne), counter);
        let saga = put(&mut g, P, "The First Iroan Games", Zone::Hand);
        cast(&mut g, saga, None);
        settle(&mut g);
        let soldier = g.controlled_token_ids(P).next().unwrap();
        assert_eq!(stats(&g, soldier), (2, 2));
        assert_eq!(g.counter_count(soldier, CounterKind::PlusOne), 1);
    }
}

#[test]
fn ancient_triples_lotus_and_land_mana_but_neither_the_haven_trigger_nor_gold() {
    let mut g = scenario(P);
    put(&mut g, P, "Nyxbloom Ancient", Zone::Battlefield);
    let land = put(&mut g, P, "Island", Zone::Battlefield);
    let haven = put(&mut g, P, "Wolfwillow Haven", Zone::Hand);
    cast(&mut g, haven, Some(Target::Card(land)));
    settle(&mut g);
    let lotus = put(&mut g, P, "Nyx Lotus", Zone::Battlefield);
    g.create_tokens(P, Card::from_catalogue_id(10352), 1, false);
    let gold = g.controlled_token_ids(P).next().unwrap();
    g.state.players[P.index()].mana = [0; 6];
    branch(&mut g, Action::TapMana { card: land });
    assert_eq!(g.state.players[P.index()].mana, [0, 3, 0, 0, 1, 0]);
    branch(&mut g, mana(lotus, [0, 0, 0, 0, 4, 0]));
    assert_eq!(g.state.players[P.index()].mana, [0, 3, 0, 0, 13, 0]);
    branch(&mut g, mana(gold, [1, 0, 0, 0, 0, 0]));
    assert_eq!(g.state.players[P.index()].mana, [1, 3, 0, 0, 13, 0]);
}

#[test]
fn a_short_pursuit_reveals_three_and_feeds_grovedancer_twice_then_nylea_finds_nothing() {
    let mut g = scenario(P);
    for id in g.state.players[P.index()].library.clone() {
        g.move_object(id, Zone::Exile);
    }
    put(&mut g, P, "Skola Grovedancer", Zone::Battlefield);
    let god = put(&mut g, P, "Nylea, Keen-Eyed", Zone::Battlefield);
    let [forest, bear, island] =
        ["Forest", "Bear Cub", "Island"].map(|name| put(&mut g, P, name, Zone::Library));
    let spell = put(&mut g, P, "Relentless Pursuit", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(
        g.observe(P.other())
            .library_selection
            .unwrap()
            .remaining
            .len(),
        3
    );
    branch(&mut g, Action::SelectLibrary { card: bear });
    branch(&mut g, Action::FinishLibrarySelection);
    for id in [forest, island] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.object_view(bear).zone, Zone::Hand);
    assert!(g.state.players[P.index()].library.is_empty());
    assert_eq!(g.state.ordering_triggers.len(), 2);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 22);
    let cost = [0, 0, 0, 0, 1, 2];
    g.state.players[P.index()].mana = cost;
    branch(
        &mut g,
        Action::Activate {
            card: god,
            ability: 0,
            target: None,
            payment: cost,
            counter_payment: Counters::default(),
        },
    );
    settle(&mut g);
    assert!(g.outcome().is_none());
    assert_eq!(g.hand_count(P), 1);
    assert!(g.observe(P).library_selection.is_none());
}

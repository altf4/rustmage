//! Additional gameplay evidence for reused artifacts and lands.
use crate::{
    flows::{advance, announce_activation},
    forks::{aim, branch},
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn millstone_can_target_its_controller_with_one_card_left() {
    for p in [P, Q] {
        let mut g = scenario(p);
        let stone = put(&mut g, p, "Millstone", Battlefield);
        let library = g.state.players[p.index()].library.to_vec();
        for &id in &library[1..] {
            g.move_object(id, Hand);
        }
        let foreign = g.state.players[p.other().index()].library.clone();
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
        announce_activation(&mut g, stone, 0);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(stone),
            },
        );
        aim(&mut g, Target::Player(p));
        pay(&mut g);
        assert!(g.object_view(stone).tapped);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert!(g.state.players[p.index()].library.contains(&library[0]));
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(g.object_view(library[0]).zone, Graveyard);
        assert!(g.state.players[p.index()].library.is_empty());
        assert_eq!(g.state.players[p.other().index()].library, foreign);
        assert!(g.outcome().is_none());
    }
}

#[test]
fn sliver_construct_receives_friendly_bonuses_global_mana_and_attack_triggers() {
    let mut g = scenario(P);
    let construct = put(&mut g, P, "Sliver Construct", Hand);
    let other = put(&mut g, Q, "Sliver Construct", Battlefield);
    let lord = put(&mut g, Q, "Predatory Sliver", Battlefield);
    let gemhide = put(&mut g, Q, "Gemhide Sliver", Battlefield);
    cast(&mut g, construct, None);
    settle(&mut g);
    let current = g.object_view(construct);
    assert_eq!(current.kinds, ARTIFACT_KIND | CREATURE_KIND);
    assert!(current.has_subtype("Sliver"));
    assert_eq!(stats(&g, construct), (2, 2));
    assert_eq!(stats(&g, other), (3, 3));
    let blue = [0, 1, 0, 0, 0, 0];
    let grant = Action::AnnounceGrantedManaTemplate {
        source: g.object_ref(construct),
        grantor: g.object_ref(gemhide),
        ability: 0,
        production: blue,
    };
    reject(&mut g, grant.clone());
    put(&mut g, P, "Blur Sliver", Battlefield);
    put(&mut g, P, "Predatory Sliver", Battlefield);
    g.change_controller(g.object_ref(lord), P);
    assert_eq!(stats(&g, construct), (4, 4));
    assert_eq!(stats(&g, other), (2, 2));
    let mut mana = g.clone();
    mana.state.players[0].mana = [0; 6];
    branch(&mut mana, grant);
    if matches!(mana.state.pending, Pending::PayCosts { .. }) {
        pay(&mut mana);
    }
    if matches!(mana.state.pending, Pending::EffectMana { .. }) {
        act(&mut mana, Action::ChooseMana { production: blue });
    }
    assert!(mana.object_view(construct).tapped);
    assert_eq!(mana.state.players[0].mana, blue);
    put(&mut g, P, "Leeching Sliver", Battlefield);
    put(&mut g, Q, "Leeching Sliver", Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    branch(&mut g, Action::Attack { card: construct });
    act(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 19));
}

#[test]
fn shimmering_grotto_can_tap_once_for_colorless_or_convert_a_separate_mana() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Shimmering Grotto", Battlefield);
    let colorless = [0, 0, 0, 0, 0, 1];
    let free = Action::ActivateMana {
        card: land,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: colorless,
    };
    let paid = |production| Action::AnnounceMana {
        card: land,
        ability: 1,
        counter_payment: Counters::default(),
        production,
    };
    g.state.players[0].mana = [0; 6];
    let mut tap = g.clone();
    branch(&mut tap, free.clone());
    assert!(tap.object_view(land).tapped);
    assert_eq!(tap.state.players[0].mana, colorless);
    reject(&mut tap, paid([1, 0, 0, 0, 0, 0]));
    for color in 0..5 {
        let mut production = [0; 6];
        production[color] = 1;
        reject(&mut g, paid(production));
        let mut filter = g.clone();
        filter.state.players[0].mana = colorless;
        reject(&mut filter, paid(colorless));
        branch(&mut filter, paid(production));
        reject(&mut filter, Action::PayCosts { payment: [0; 6] });
        act(&mut filter, Action::PayCosts { payment: colorless });
        assert!(filter.object_view(land).tapped);
        assert_eq!(filter.state.players[0].mana, production);
        assert!(filter.state.stack.is_empty());
        reject(&mut filter, free.clone());
    }
}

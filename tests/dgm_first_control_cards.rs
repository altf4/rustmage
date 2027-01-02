use crate::{
    activation,
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn krasis_incubation_releases_the_host_as_a_cost_before_its_untargeted_counters() {
    let mut g = scenario(P);
    let elf = put(&mut g, P, "Llanowar Elves", Battlefield);
    let foe = put(&mut g, Q, "Hill Giant", Battlefield);
    let aura = put(&mut g, P, "Krasis Incubation", Hand);
    cast(&mut g, aura, Some(Target::Card(elf)));
    settle(&mut g);
    let host = g.object_ref(elf);
    assert_eq!(g.object_view(aura).attached_to, Some(host));
    reject(&mut g, Action::TapMana { card: elf });
    let mut combat = g.clone();
    advance(&mut combat, |g| g.state.pending == Pending::Attackers);
    reject(&mut combat, Action::Attack { card: elf });
    act(&mut combat, Action::FinishAttackers);
    advance(&mut combat, |g| {
        g.state.active == Q && g.state.step == Step::Main1
    });
    attack(&mut combat, foe);
    advance(&mut combat, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut combat,
        Action::Block {
            blocker: elf,
            attacker: foe,
        },
    );

    g.state.players[P.index()].mana = [0, 1, 0, 0, 0, 2];
    reject(&mut g, activation(aura, 0));
    let payment = [0, 1, 0, 0, 1, 1];
    g.state.players[P.index()].mana = payment;
    act(&mut g, activation(aura, 0));
    reject(&mut g, Action::ChooseAdditionalCost { object: host });
    let object = g.object_ref(aura);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    branch(&mut g, Action::PayCosts { payment });
    assert_eq!(g.object_view(aura).zone, Hand);
    assert_eq!(g.state.stack[0].source_attachment, Some(host));
    assert!(g.state.stack[0].targets.is_empty());
    assert_eq!(g.counter_count(elf, CounterKind::PlusOne), 0);
    act(&mut g, Action::TapMana { card: elf });
    let mut blink = g.clone();
    blink.move_object(elf, Exile);
    blink.move_object(elf, Battlefield);
    settle(&mut blink);
    assert_eq!(blink.counter_count(elf, CounterKind::PlusOne), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(elf, CounterKind::PlusOne), 2);
    assert_eq!(stats(&g, elf), (3, 3));
}

#[test]
fn a_stolen_incubation_goes_home_but_can_grow_a_hexproof_enemy() {
    let mut g = scenario(Q);
    let scout = put(&mut g, Q, "Gladecover Scout", Battlefield);
    let aura = put(&mut g, Q, "Krasis Incubation", Hand);
    cast(&mut g, aura, Some(Target::Card(scout)));
    settle(&mut g);
    g.record_control(g.object_ref(aura), P, None);
    reject(&mut g, activation(aura, 0));
    act(&mut g, Action::Pass);
    act(&mut g, activation(aura, 0));
    let object = g.object_ref(aura);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    let view = g.object_view(aura);
    assert_eq!((view.zone, view.controller, view.owner), (Hand, Q, Q));
    settle(&mut g);
    assert_eq!(g.counter_count(scout, CounterKind::PlusOne), 2);
}

#[test]
fn lavinia_detains_opposing_nonlands_through_the_opponents_turn_even_after_she_leaves() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Battlefield);
    let elf = put(&mut g, Q, "Llanowar Elves", Battlefield);
    let stone = put(&mut g, Q, "Mind Stone", Battlefield);
    let land = put(&mut g, Q, "Forest", Battlefield);
    let angel = put(&mut g, Q, "Serra Angel", Battlefield);
    let lavinia = put(&mut g, P, "Lavinia of the Tenth", Hand);
    cast(&mut g, lavinia, None);
    passes(&mut g);
    assert_eq!(stats(&g, lavinia), (4, 4));
    assert!(g.keywords(lavinia).contains(Keywords::PROTECTION_RED));
    assert!(g.state.stack[0].targets.is_empty());
    let giant = put(&mut g, Q, "Hill Giant", Battlefield);
    settle(&mut g);
    let late = put(&mut g, Q, "Bear Cub", Battlefield);
    let mut red = g.clone();
    let shock = put(&mut red, P, "Shock", Hand);
    act(&mut red, Action::AnnounceCast { card: shock });
    reject(&mut red, target_card(lavinia));
    g.move_object(lavinia, Graveyard);
    attack(&mut g, ally);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    for blocker in [elf, giant] {
        reject(
            &mut g,
            Action::Block {
                blocker,
                attacker: ally,
            },
        );
    }
    for blocker in [angel, late] {
        assert!(g.legal_actions().contains(&Action::Block {
            blocker,
            attacker: ally
        }));
    }
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::Main1
    });
    let spell = put(&mut g, Q, "Grizzly Bears", Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, Action::TapMana { card: elf });
    reject(&mut g, activation(stone, 1));
    assert!(g.legal_actions().contains(&Action::TapMana { card: land }));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::Attack { card: giant });
    assert!(g.legal_actions().contains(&Action::Attack { card: angel }));
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == P && g.state.pending == Pending::Priority
    });
    act(&mut g, Action::Pass);
    assert!(g.legal_actions().contains(&activation(stone, 1)));
    branch(&mut g, Action::TapMana { card: elf });
}

#[test]
fn legions_initiative_buffs_both_colors_then_returns_the_group_to_owners_with_haste() {
    let mut g = scenario(P);
    let red = put(&mut g, P, "Goblin Piker", Battlefield);
    let white = put(&mut g, P, "Elite Vanguard", Battlefield);
    let both = put(&mut g, P, "Swiftblade Vindicator", Battlefield);
    let stolen = put(&mut g, Q, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Goblin Piker", Battlefield);
    g.change_controller(g.object_ref(stolen), P);
    let anthem = put(&mut g, P, "Legion's Initiative", Hand);
    cast(&mut g, anthem, None);
    settle(&mut g);
    for (card, expected) in [
        (red, (3, 1)),
        (white, (2, 2)),
        (both, (2, 2)),
        (stolen, (2, 2)),
        (enemy, (2, 1)),
    ] {
        assert_eq!(stats(&g, card), expected);
    }
    let before = g.object_ref(red);
    let payment = [1, 0, 0, 1, 0, 0];
    g.state.players[P.index()].mana = payment;
    act(&mut g, activation(anthem, 0));
    branch(&mut g, Action::PayCosts { payment });
    assert_eq!(g.object_view(anthem).zone, Exile);
    assert_eq!(g.object_ref(red), before);
    assert_eq!(stats(&g, both), (1, 1));
    passes(&mut g);
    for card in [red, white, both, stolen] {
        assert_eq!(g.object_view(card).zone, Exile);
    }
    assert_eq!(g.object_view(enemy).zone, Battlefield);
    g.move_object(white, Hand);
    g.move_object(white, Exile);
    passes(&mut g);
    assert_eq!(g.state.step, Step::BeginCombat);
    assert_eq!(g.state.stack[0].source.unwrap().id, anthem);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_ne!(g.object_ref(red), before);
    for (id, controller) in [(red, P), (both, P), (stolen, Q)] {
        let view = g.object_view(id);
        assert_eq!((view.zone, view.controller), (Battlefield, controller));
        assert!(view.keywords.contains(Keywords::HASTE));
    }
    assert_eq!(g.object_view(white).zone, Exile);
    assert_eq!(g.object_view(anthem).zone, Exile);
    assert!(!g.keywords(enemy).contains(Keywords::HASTE));
    attack(&mut g, red);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::BeginCombat
    });
    assert!(g.state.stack.is_empty());
    for id in [red, both, stolen] {
        assert!(!g.keywords(id).contains(Keywords::HASTE));
    }
}

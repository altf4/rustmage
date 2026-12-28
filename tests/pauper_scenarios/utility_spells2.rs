//! Group changes during combat and flashback costs paid from the graveyard.
use super::permanents::activate;
use super::sacrifices::pay_flashback;
use crate::flows::{advance, attack, spree};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn wirewood_hits_flyers_and_players_together_or_cycles_for_two() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Claws of Wirewood", Zone::Hand);
    let dragon = put(&mut g, P, "Shivan Dragon", Zone::Battlefield);
    let small = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    let ground = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let mut cycled = g.clone();
    cycled.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    activate(&mut cycled, card, 0, None);
    assert_eq!(cycled.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(cycled.state.players[0].mana, [0; 6]);
    assert_eq!(cycled.object_view(card).zone, Zone::Graveyard);
    assert!(cycled.on_battlefield(small));
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 17);
    assert_eq!(g.state.players[1].life, 17);
    assert_eq!(g.object_view(dragon).damage, 3);
    assert_eq!(g.object_view(small).zone, Zone::Graveyard);
    assert!(g.on_battlefield(ground) && g.object_view(ground).damage == 0);
}
#[test]
fn hearth_charm_only_pumps_attackers_and_can_prevent_blocks() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Hearth Charm", Zone::Hand);
    let artifact = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let mut removal = g.clone();
    spree(&mut removal, card, 0, &[Target::Card(artifact)]);
    settle(&mut removal);
    assert_eq!(removal.object_view(artifact).zone, Zone::Graveyard);
    let mut evasion = g.clone();
    act(&mut evasion, Action::AnnounceCast { card });
    act(&mut evasion, Action::ChooseMode { mode: 2 });
    reject(
        &mut evasion,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(
        &mut evasion,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    pay(&mut evasion);
    settle(&mut evasion);
    attack(&mut evasion, attacker);
    advance(&mut evasion, |g| g.state.pending == Pending::Blockers);
    reject(&mut evasion, Action::Block { attacker, blocker });
    attack(&mut g, attacker);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    spree(&mut g, card, 1, &[]);
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (3, 2));
    assert_eq!(stats(&g, other), (3, 3));
    assert_eq!(stats(&g, blocker), (2, 2));
    g.finish_cleanup();
    assert_eq!(stats(&g, attacker), (2, 2));
}
#[test]
fn flash_of_defiance_also_checks_the_color_of_late_blockers() {
    for flashback in [false, true] {
        let mut g = scenario(P);
        let card = put(
            &mut g,
            P,
            "Flash of Defiance",
            if flashback {
                Zone::Graveyard
            } else {
                Zone::Hand
            },
        );
        let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let green = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let blue = put(&mut g, Q, "Coral Merfolk", Zone::Battlefield);
        if flashback {
            g.state.players[0].life = 2;
            reject(&mut g, Action::AnnounceFlashback { card });
            g.state.players[0].life = 20;
            act(&mut g, Action::AnnounceFlashback { card });
            pay_flashback(&mut g, &[]);
        } else {
            cast(&mut g, card, None);
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(card).zone,
            if flashback {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(g.state.players[0].life, if flashback { 17 } else { 20 });
        let white = put(&mut g, Q, "Squire", Zone::Battlefield);
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        for blocker in [green, white] {
            reject(&mut g, Action::Block { attacker, blocker });
        }
        act(
            &mut g,
            Action::Block {
                attacker,
                blocker: blue,
            },
        );
    }
}
#[test]
fn vial_replaces_itself_then_stops_either_attacking_or_blocking() {
    for attacking in [false, true] {
        let mut g = scenario(P);
        let id = super::permanents::play(&mut g, "Alchemist's Vial", None);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let other = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Coral Merfolk", Zone::Battlefield);
        let victim = if attacking { attacker } else { blocker };
        activate(&mut g, id, 0, Some(Target::Card(victim)));
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        if attacking {
            reject(&mut g, Action::Attack { card: attacker });
            act(&mut g, Action::Attack { card: other });
        } else {
            act(&mut g, Action::Attack { card: attacker });
            act(&mut g, Action::FinishAttackers);
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            reject(&mut g, Action::Block { attacker, blocker });
        }
    }
}
#[test]
fn binding_agony_uses_the_actual_damage_and_the_bearers_controller() {
    for side in [P, Q] {
        let mut g = scenario(P);
        let unit = put(&mut g, side, "Grizzly Bears", Zone::Battlefield);
        let aura = super::permanents::play(&mut g, "Binding Agony", Some(Target::Card(unit)));
        g.add_counter(unit, CounterKind::Shield, 1);
        super::permanents::resolve_on(&mut g, "Shock", unit);
        assert_eq!(g.state.players[side.index()].life, 20);
        assert!(g.on_battlefield(unit));
        super::permanents::resolve_on(&mut g, "Shock", unit);
        assert_eq!(g.object_view(unit).zone, Zone::Graveyard);
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        assert_eq!(g.state.players[side.index()].life, 18);
        assert_eq!(g.state.players[side.other().index()].life, 20);
    }
}

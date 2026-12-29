//! Black devotion is read at cost determination, while resolving or continuously.
use crate::support::*;
use crate::thb::{aim, branch, pay_card};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn catoblepas_counts_only_live_black_symbols_as_the_entry_trigger_resolves() {
    let p = Player::P1;
    let mut g = scenario(p);
    let ally = put(&mut g, p, "Nyxborn Marauder", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Colossal Dreadmaw", Zone::Battlefield);
    let source = put(&mut g, p, "Blight-Breath Catoblepas", Zone::Hand);
    cast(&mut g, source, None);
    passes(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    aim(&mut g, Target::Card(enemy));
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(ally), p.other());
    settle(&mut stolen);
    assert_eq!(stats(&stolen, enemy), (4, 4));
    settle(&mut g);
    assert_eq!(stats(&g, enemy), (2, 2));
    g.move_object(ally, Zone::Hand);
    assert_eq!(stats(&g, enemy), (2, 2));
    g.state.step = Step::End;
    passes(&mut g);
    assert_eq!(stats(&g, enemy), (6, 6));
}

#[test]
fn drag_to_the_underworld_reduces_only_the_generic_part_of_its_own_cost() {
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Nyxborn Marauder", Zone::Battlefield);
    let card = put(&mut g, p, "Drag to the Underworld", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 0];
    reject(&mut g, Action::AnnounceCast { card });
    put(&mut g, p, "Bloodletter of Aclazotz", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card });
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 0];
    cast(&mut g, card, Some(Target::Card(target)));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn gray_merchant_gains_the_actual_loss_including_bloodletters_replacement() {
    let p = Player::P0;
    for doubled in [false, true] {
        let mut g = scenario(p);
        if doubled {
            put(&mut g, p, "Bloodletter of Aclazotz", Zone::Battlefield);
        }
        let merchant = put(&mut g, p, "Gray Merchant of Asphodel", Zone::Hand);
        cast(&mut g, merchant, None);
        settle(&mut g);
        let amount = if doubled { 10 } else { 2 };
        assert_eq!(g.state.players[p.other().index()].life, 20 - amount);
        assert_eq!(g.state.players[p.index()].life, 20 + amount);
        assert_eq!(
            g.state.players[p.other().index()].damage_received_this_turn,
            0
        );
    }
}

#[test]
fn shimmercreep_gains_the_color_count_even_when_bloodletter_doubles_the_loss() {
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        put(&mut g, p, "Bloodletter of Aclazotz", Zone::Battlefield);
        put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let source = put(&mut g, p, "Shimmercreep", Zone::Hand);
        cast(&mut g, source, None);
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 16);
        assert_eq!(g.state.players[p.index()].life, 22);
    }
}

#[test]
fn erebos_loses_creature_type_as_an_activation_cost_and_still_offers_the_draw() {
    let p = Player::P1;
    let mut g = scenario(p);
    let god = put(&mut g, p, "Erebos, Bleak-Hearted", Zone::Hand);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut g, god, None);
    settle(&mut g);
    assert_eq!(g.object_view(god).kinds, 32);
    assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
    let cost = put(&mut g, p, "Nyxborn Marauder", Zone::Battlefield);
    put(&mut g, p, "Nyxborn Marauder", Zone::Battlefield);
    assert!(g.is_creature(god));
    assert_eq!(stats(&g, god), (5, 6));
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 1];
    branch(&mut g, activate(god));
    aim(&mut g, Target::Card(victim));
    for id in [god, victim] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    pay_card(&mut g, cost);
    pay(&mut g);
    assert_eq!(g.object_view(cost).zone, Zone::Graveyard);
    assert!(!g.is_creature(god));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    for accept in [false, true] {
        let mut child = g.clone();
        branch(
            &mut child,
            if accept {
                Action::PayResolutionLife
            } else {
                Action::DeclineResolutionLife
            },
        );
        settle(&mut child);
        assert_eq!(child.hand_count(p), usize::from(accept));
        assert_eq!(
            child.state.players[p.index()].life,
            if accept { 18 } else { 20 }
        );
        assert_eq!(stats(&child, victim), (1, 2));
        child.state.step = Step::End;
        passes(&mut child);
        assert_eq!(stats(&child, victim), (3, 3));
    }
}

#[test]
fn tymaret_updates_toughness_in_all_zones_and_only_counts_creature_cards_actually_exiled() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ally = put(&mut g, p, "Nyxborn Marauder", Zone::Battlefield);
    let card = put(&mut g, p, "Tymaret, Chosen from Death", Zone::Hand);
    assert_eq!(stats(&g, card), (2, 2));
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(stats(&g, card), (2, 4));
    g.move_object(ally, Zone::Graveyard);
    assert_eq!(stats(&g, card), (2, 2));
    let foreign = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    let land = put(&mut g, p.other(), "Island", Zone::Graveyard);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 1];
    branch(&mut g, activate(card));
    for (ids, stale, amount) in [
        (vec![], false, 0),
        (vec![land], false, 0),
        (vec![ally, land], false, 1),
        (vec![ally, foreign], false, 2),
        (vec![ally, foreign], true, 1),
    ] {
        let mut child = g.clone();
        for &id in &ids {
            branch(
                &mut child,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        if child.legal_actions().contains(&Action::FinishTargets) {
            branch(&mut child, Action::FinishTargets);
        }
        pay(&mut child);
        if stale {
            child.move_object(ally, Zone::Hand);
        }
        settle(&mut child);
        assert_eq!(child.state.players[p.index()].life, 20 + amount);
        assert_eq!(child.state.players[p.index()].mana, [0; 6]);
        for id in ids {
            assert_eq!(
                child.object_view(id).zone,
                if stale && id == ally {
                    Zone::Hand
                } else {
                    Zone::Exile
                }
            );
        }
    }
}

//! Static activation grants follow live Sliver subtypes and their providers.
use crate::flows::{apply_raw_and_index, attack, choose_targets};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn grant(g: &Game, source: CardId, giver: CardId) -> Action {
    Action::AnnounceSubtypeGrant {
        source: g.object_ref(source),
        grantor: g.object_ref(giver),
        ability: 0,
    }
}
fn pay_grant(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
#[test]
fn sliver_boosts_apply_to_each_side_and_survive_losing_the_grantor() {
    for (name, power, toughness) in [("Armor Sliver", 0, 1), ("Barbed Sliver", 1, 0)] {
        for owner in [P, Q] {
            let mut g = scenario(P);
            let giver = put(&mut g, owner, name, Zone::Battlefield);
            let recipient = put(&mut g, P, "Amoeboid Changeling", Zone::Battlefield);
            let wrong = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            let [start, bad, own] = [recipient, wrong, giver].map(|id| grant(&g, id, giver));
            reject(&mut g, bad);
            assert_eq!(g.legal_actions().contains(&own), owner == P);
            let before = stats(&g, recipient);
            g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
            reject(&mut g, start.clone());
            g.state.players[0].mana[5] = 2;
            apply_raw_and_index(&mut g, start);
            pay(&mut g);
            g.move_object(giver, Zone::Graveyard);
            settle(&mut g);
            assert_eq!(
                stats(&g, recipient),
                (before.0 + power, before.1 + toughness)
            );
            g.begin_step(Step::Cleanup);
            g.finish_cleanup();
            assert_eq!(stats(&g, recipient), before);
        }
    }
}

#[test]
fn sliver_mana_uses_each_recipient_and_its_own_cost() {
    for (name, basal) in [("Basal Sliver", true), ("Gemhide Sliver", false)] {
        let mut g = scenario(P);
        let giver = put(&mut g, Q, name, Zone::Battlefield);
        let recipient = put(&mut g, P, "Amoeboid Changeling", Zone::Battlefield);
        g.state.players[0].mana = [0; 6];
        let activate = |production| Action::AnnounceGrantedManaTemplate {
            source: g.object_ref(recipient),
            grantor: g.object_ref(giver),
            ability: 0,
            production,
        };
        for color in 0..=5 {
            let mut branch = g.clone();
            let mut production = [0; 6];
            production[color] = if basal { 2 } else { 1 };
            let start = activate(production);
            if if basal { color != 2 } else { color == 5 } {
                reject(&mut branch, start);
                continue;
            }
            branch.state.objects[recipient as usize].tapped = true;
            if !basal {
                reject(&mut branch, start.clone());
                branch.state.objects[recipient as usize].tapped = false;
            }
            apply_raw_and_index(&mut branch, start);
            pay_grant(&mut branch);
            if matches!(branch.state.pending, Pending::EffectMana { .. }) {
                act(&mut branch, Action::ChooseMana { production });
            }
            assert_eq!(branch.state.players[0].mana, production);
            assert_eq!(branch.object_view(giver).zone, Zone::Battlefield);
            if basal {
                assert_eq!(branch.object_view(recipient).zone, Zone::Graveyard);
            } else {
                assert!(branch.object_view(recipient).tapped);
            }
        }
    }
}

#[test]
fn sliver_sacrifices_make_both_players_discard_or_only_the_activator_draw() {
    for (name, generic, discard) in [("Mindlash Sliver", 1, true), ("Mnemonic Sliver", 2, false)] {
        let mut g = scenario(P);
        let giver = put(&mut g, Q, name, Zone::Battlefield);
        let recipient = put(&mut g, P, "Amoeboid Changeling", Zone::Battlefield);
        let [ours, theirs] = [P, Q].map(|p| put(&mut g, p, "Island", Zone::Hand));
        let start = grant(&g, recipient, giver);
        g.state.players[0].mana = [0, 0, 0, 0, 0, generic];
        apply_raw_and_index(&mut g, start);
        pay(&mut g);
        assert_eq!(g.object_view(recipient).zone, Zone::Graveyard);
        assert_eq!(g.object_view(giver).zone, Zone::Battlefield);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        if discard {
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            for card in [ours, theirs] {
                if g.legal_actions().contains(&Action::Discard { card }) {
                    act(&mut g, Action::Discard { card });
                }
            }
        }
        settle(&mut g);
        assert_eq!(
            [g.hand_count(P), g.hand_count(Q)],
            if discard { [0, 0] } else { [2, 1] }
        );
    }
}

#[test]
fn granted_taps_check_who_controls_the_sliver_and_whether_hellbent_is_active() {
    for (name, hellbent) in [("Screeching Sliver", false), ("Bladeback Sliver", true)] {
        let mut g = scenario(P);
        let recipient = put(&mut g, P, "Amoeboid Changeling", Zone::Battlefield);
        let top = put(&mut g, Q, "Hill Giant", Zone::Library);
        let giver = put(&mut g, Q, name, Zone::Battlefield);
        let mut start = grant(&g, recipient, giver);
        if hellbent {
            reject(&mut g, start);
            g.record_control(g.object_ref(giver), P, None);
            start = grant(&g, recipient, giver);
            let spare = put(&mut g, P, "Island", Zone::Hand);
            reject(&mut g, start.clone());
            g.move_object(spare, Zone::Graveyard);
        }
        apply_raw_and_index(&mut g, start);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(recipient),
            },
        );
        choose_targets(&mut g, &[Target::Player(Q)]);
        pay_grant(&mut g);
        assert!(g.object_view(recipient).tapped);
        put(&mut g, P, "Island", Zone::Hand);
        settle(&mut g);
        assert_eq!(g.state.players[1].life, if hellbent { 19 } else { 20 });
        assert_eq!(
            g.object_view(top).zone,
            if hellbent {
                Zone::Library
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn combat_grants_check_enchanted_and_threshold_at_announcement() {
    for (name, threshold) in [("Freewind Equenaut", false), ("Vigilant Sentry", true)] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        if threshold {
            for _ in 0..6 {
                put(&mut g, P, "Forest", Zone::Graveyard);
            }
            assert_eq!(stats(&g, card), (2, 2));
        } else {
            assert!(g.keywords(card).contains(Keywords::FLYING));
        }
        let start = Action::AnnounceSourceGrant {
            source: g.object_ref(card),
            ability: 0,
        };
        let mut absent = g.clone();
        attack(&mut absent, attacker);
        reject(&mut absent, start.clone());
        let provider = if threshold {
            let last = put(&mut g, P, "Forest", Zone::Graveyard);
            assert_eq!(stats(&g, card), (3, 3));
            last
        } else {
            let aura = put(&mut g, P, "Knight's Pledge", Zone::Hand);
            cast(&mut g, aura, Some(Target::Card(card)));
            settle(&mut g);
            aura
        };
        attack(&mut g, attacker);
        apply_raw_and_index(&mut g, start);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(idle),
            },
        );
        choose_targets(&mut g, &[Target::Card(attacker)]);
        pay_grant(&mut g);
        assert!(g.object_view(card).tapped);
        g.move_object(provider, Zone::Exile);
        settle(&mut g);
        assert_eq!(stats(&g, card), (2, 2));
        if threshold {
            assert_eq!(stats(&g, attacker), (6, 6));
        } else {
            assert_eq!(g.object_view(attacker).damage, 2);
        }
    }
}

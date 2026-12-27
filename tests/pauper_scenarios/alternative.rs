use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::pass_pair;
use super::sacrifices::pay_flashback;
use crate::flows::{apply_raw_and_index, choose_targets};
use rustmage::PaidCastOrigin;

const Q: Player = Player::P1;
fn special(g: &Game, card: CardId) -> Action {
    Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(card),
        face: CastFace::Normal,
        cost: ManaCost::ZERO,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}
#[test]
fn mountain_sacrifices_are_alternatives_and_update_resolution_counts() {
    for name in [
        "Fireblast",
        "Thunderclap",
        "Crash",
        "Downhill Charge",
        "Mine Collapse",
    ] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, name, Zone::Hand);
        let b = put(
            &mut g,
            Q,
            if name == "Crash" {
                "Bone Saw"
            } else {
                "Colossal Dreadmaw"
            },
            Zone::Battlefield,
        );
        let target = Target::Card(b);
        let wrong = put(&mut g, P, "Forest", Zone::Battlefield);
        put(&mut g, Q, "Mountain", Zone::Battlefield);
        let action = special(&g, spell);
        reject(&mut g, action.clone());
        let mut regular = g.clone();
        cast(&mut regular, spell, Some(target));
        assert!(
            regular
                .state
                .stack
                .last()
                .unwrap()
                .cast
                .unwrap()
                .printed_mana_alternative
                .is_none()
        );
        assert_eq!(regular.object_view(wrong).zone, Zone::Battlefield);
        g.state.players[0].mana = [0; 6];
        g.state.objects[wrong as usize].tapped = true;
        let first = put(&mut g, P, "Mountain", Zone::Battlefield);
        if name == "Fireblast" {
            reject(&mut g, action.clone());
        }
        let second = put(&mut g, P, "Mountain", Zone::Battlefield);
        for id in [first, second] {
            g.state.objects[id as usize].tapped = true;
        }
        apply_raw_and_index(&mut g, action);
        choose_targets(&mut g, &[target]);
        let fuel = if name == "Fireblast" {
            vec![first, second]
        } else {
            vec![first]
        };
        pay_flashback(&mut g, &fuel);
        for id in fuel {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard, "{name}");
        }
        let cast = g.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(cast.printed_mana_alternative, Some(ManaCost::ZERO));
        assert_eq!(cast.payment, [0; 6]);
        settle(&mut g);
        match name {
            "Fireblast" => assert_eq!(g.object_view(b).damage, 4),
            "Mine Collapse" => assert_eq!(g.object_view(b).damage, 5),
            "Thunderclap" => assert_eq!(g.object_view(b).damage, 3),
            "Crash" => assert_eq!(g.object_view(b).zone, Zone::Graveyard),
            _ => assert_eq!(stats(&g, b), (7, 6)),
        }
    }
}

#[test]
fn life_tapping_and_return_costs_need_qualifying_lands() {
    for (name, land, life) in [
        ("Snuff Out", "Swamp", 4),
        ("Rouse", "Swamp", 2),
        ("Orim's Cure", "Plains", 0),
        ("Ramosian Rally", "Plains", 0),
        ("Tidal Bore", "Island", 0),
    ] {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let b = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, P, name, Zone::Hand);
        let special = special(&g, spell);
        g.state.players[0].mana = [0; 6];
        put(&mut g, Q, land, Zone::Battlefield);
        reject(&mut g, special.clone());
        let own = put(&mut g, P, land, Zone::Battlefield);
        g.state.objects[own as usize].tapped = true;
        if land == "Plains" {
            g.state.objects[a as usize].tapped = true;
            reject(&mut g, special.clone());
            g.state.objects[a as usize].tapped = false;
            g.state.objects[a as usize].summoning_sick = true;
        }
        if life != 0 {
            g.state.players[0].life = life - 1;
            reject(&mut g, special.clone());
            g.state.players[0].life = 20;
        }
        apply_raw_and_index(&mut g, special);
        if name != "Ramosian Rally" {
            choose_targets(&mut g, &[Target::Card(b)]);
        }
        let fuel = match land {
            "Swamp" => vec![],
            "Plains" => vec![a],
            _ => vec![own],
        };
        pay_flashback(&mut g, &fuel);
        assert_eq!(g.state.players[0].life, 20 - life, "{name}");
        assert_eq!(g.object_view(a).tapped, land == "Plains");
        assert_eq!(
            g.object_view(own).zone,
            if land == "Island" {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
        pass_pair(&mut g);
        if name == "Tidal Bore" {
            act(&mut g, Action::ChooseOptional { accept: false });
        }
        settle(&mut g);
        match name {
            "Rouse" => assert_eq!(stats(&g, b), (5, 3)),
            "Snuff Out" => assert_eq!(g.object_view(b).zone, Zone::Graveyard),
            "Ramosian Rally" => assert_eq!(stats(&g, a), (3, 3)),
            "Orim's Cure" => {
                let event = DamageEvent {
                    source: g.damage_source(a),
                    target: Target::Card(b),
                    amount: 5,
                    combat: false,
                    preventable: true,
                };
                g.apply_damage_batch(&[event]);
                g.advance_replacements(true);
                assert_eq!(g.object_view(b).damage, 1);
            }
            _ => assert!(!g.object_view(b).tapped),
        }
    }
}

#[test]
fn battle_screech_uses_three_white_creatures_only_for_flashback() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Battle Screech", Zone::Hand);
    cast(&mut g, card, None);
    settle(&mut g);
    let mut birds = g.controlled_token_ids(P).collect::<Vec<_>>();
    assert_eq!(birds.len(), 2);
    for &id in &birds {
        assert_eq!(stats(&g, id), (1, 1));
        assert!(g.keywords(id).contains(Keywords::FLYING));
    }
    g.state.players[0].mana = [0; 6];
    let wrong = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, Q, "Elite Vanguard", Zone::Battlefield);
    let tapped = put(&mut g, P, "Elite Vanguard", Zone::Battlefield);
    g.state.objects[tapped as usize].tapped = true;
    reject(&mut g, Action::AnnounceFlashback { card });
    let other = put(&mut g, P, "Elite Vanguard", Zone::Battlefield);
    g.state.objects[other as usize].summoning_sick = true;
    birds.push(other);
    apply_raw_and_index(&mut g, Action::AnnounceFlashback { card });
    pay_flashback(&mut g, &birds);
    assert!(birds.iter().all(|&id| g.object_view(id).tapped));
    assert!(!g.object_view(wrong).tapped);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 4);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
}

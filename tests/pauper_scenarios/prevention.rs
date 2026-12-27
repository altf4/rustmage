use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::pass_pair;
use crate::flows::{advance, apply_raw_and_index, attack, cast_x, choose_targets, resolve};
const Q: Player = Player::P1;
fn hit(g: &mut Game, source: CardId, target: Target, amount: i128) {
    let event = DamageEvent {
        source: g.damage_source(source),
        target,
        amount,
        combat: false,
        preventable: true,
    };
    g.apply_damage_batch(&[event]);
    g.advance_replacements(true);
}

#[test]
fn limited_shields_work_for_both_players_and_permanents() {
    for (name, limit, draws) in [
        ("Bandage", 1, 1),
        ("Withstand", 3, 1),
        ("Hold at Bay", 7, 0),
        ("Mending Hands", 4, 0),
        ("Shieldmate's Blessing", 3, 0),
    ] {
        for creature in [false, true] {
            let mut g = scenario(P);
            let source = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
            let recipient = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
            let target = if creature {
                Target::Card(recipient)
            } else {
                Target::Player(Q)
            };
            let card = put(&mut g, P, name, Zone::Hand);
            cast(&mut g, card, Some(target));
            settle(&mut g);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, draws);
            hit(&mut g, source, target, 1);
            hit(&mut g, source, target, limit + 1);
            assert_eq!(
                g.object_view(recipient).damage,
                if creature { 2 } else { 0 }
            );
            assert_eq!(g.state.players[1].life, if creature { 20 } else { 18 });
            assert!(g.observe(P).creature_damage_shields.is_empty());
        }
    }
}

#[test]
fn life_gain_and_prevention_modes_have_different_legal_recipients() {
    for (name, value) in [
        ("Healing Salve", 3),
        ("Healing Leaves", 3),
        ("Recuperate", 6),
        ("Alabaster Potion", 4),
        ("Ivory Charm", 1),
    ] {
        for mode in 0..if name == "Ivory Charm" { 3 } else { 2 } {
            let mut g = scenario(P);
            let id = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
            let source = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
            let card = put(&mut g, P, name, Zone::Hand);
            act(&mut g, Action::AnnounceCast { card });
            if name == "Alabaster Potion"
                && g.legal_actions().contains(&Action::ChooseX { value: 4 })
            {
                act(&mut g, Action::ChooseX { value: 4 });
            }
            act(&mut g, Action::ChooseMode { mode });
            if name == "Alabaster Potion"
                && g.legal_actions().contains(&Action::ChooseX { value: 4 })
            {
                act(&mut g, Action::ChooseX { value: 4 });
            }
            let targets = if mode == 0 {
                if matches!(name, "Recuperate" | "Ivory Charm") {
                    vec![]
                } else {
                    vec![Target::Player(Q)]
                }
            } else {
                vec![Target::Card(id)]
            };
            choose_targets(&mut g, &targets);
            pay(&mut g);
            settle(&mut g);
            if name == "Ivory Charm" && mode == 0 {
                assert_eq!(stats(&g, id), (1, 3));
                assert_eq!(stats(&g, source), (0, 2));
            } else if name == "Ivory Charm" && mode == 1 {
                assert!(g.object_view(id).tapped);
            } else if mode == 0 {
                assert_eq!(
                    g.state.players[usize::from(name != "Recuperate")].life,
                    20 + value
                );
            } else {
                hit(&mut g, source, Target::Card(id), value + 1);
                assert_eq!(g.object_view(id).damage, 1, "{name}");
            }
        }
    }
}

#[test]
fn damage_filters_distinguish_creatures_from_players_and_sources() {
    for name in [
        "Riot Control",
        "Ethereal Haze",
        "Blinding Fog",
        "Forfend",
        "Leap of Faith",
        "Indestructible Aura",
        "Shielded Passage",
        "Redeem",
        "Soul Parry",
    ] {
        let mut g = scenario(P);
        let left = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let right = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let all = matches!(
            name,
            "Riot Control" | "Ethereal Haze" | "Blinding Fog" | "Forfend"
        );
        if name == "Redeem" {
            act(&mut g, Action::AnnounceCast { card });
            choose_targets(&mut g, &[Target::Card(left), Target::Card(right)]);
            pay(&mut g);
        } else {
            cast(&mut g, card, (!all).then_some(Target::Card(left)));
        }
        settle(&mut g);
        if name == "Leap of Faith" {
            assert!(g.keywords(left).contains(Keywords::FLYING));
        }
        if name == "Blinding Fog" {
            assert!(g.keywords(left).contains(Keywords::HEXPROOF));
        }
        hit(&mut g, right, Target::Card(left), 1);
        hit(&mut g, left, Target::Card(right), 1);
        hit(&mut g, right, Target::Player(P), 1);
        let (a, b, hp) = match name {
            "Riot Control" => (1, 1, 21),
            "Ethereal Haze" => (0, 0, 20),
            "Blinding Fog" | "Forfend" | "Redeem" => (0, 0, 19),
            "Soul Parry" => (1, 0, 19),
            _ => (0, 1, 19),
        };
        assert_eq!(g.object_view(left).damage, a, "{name}");
        assert_eq!(g.object_view(right).damage, b, "{name}");
        assert_eq!(g.state.players[0].life, hp, "{name}");
    }
}

fn upkeep(g: &mut Game) {
    advance(g, |g| g.state.active == Q && g.state.step == Step::Upkeep);
    resolve(g);
}

#[test]
fn combat_shields_use_the_attackers_current_keywords_color_and_power() {
    for (name, body, damage) in [
        ("Tanglesap", "Hill Giant", 0),
        ("Tanglesap", "Colossal Dreadmaw", 6),
        ("Hunter's Ambush", "Hill Giant", 0),
        ("Hunter's Ambush", "Grizzly Bears", 2),
        ("Subdue", "Hill Giant", 0),
        ("Restrain", "Hill Giant", 0),
        ("Warning", "Hill Giant", 0),
        ("Foxfire", "Hill Giant", 0),
        ("Balduvian Rage", "Hill Giant", 6),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, body, Zone::Battlefield);
        let spell = put(&mut g, P, name, Zone::Hand);
        attack(&mut g, id);
        g.state.players[0].mana = [8; 6];
        if name == "Balduvian Rage" {
            cast_x(&mut g, spell, 3, &[Target::Card(id)]);
        } else {
            cast(
                &mut g,
                spell,
                (!matches!(name, "Tanglesap" | "Hunter's Ambush")).then_some(Target::Card(id)),
            );
        }
        settle(&mut g);
        if name == "Subdue" {
            assert_eq!(stats(&g, id), (3, 7));
        }
        if name == "Foxfire" {
            assert!(!g.object_view(id).tapped);
        }
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            u64::from(name == "Restrain")
        );
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        assert_eq!(g.state.players[1].life, 20 - damage, "{name}");
        if matches!(name, "Foxfire" | "Balduvian Rage") {
            upkeep(&mut g);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        }
    }
}

#[test]
fn slow_cantrips_wait_for_the_next_turns_upkeep() {
    for name in [
        "Blessed Wine",
        "Feral Instinct",
        "Fevered Strength",
        "Lightning Blow",
        "Updraft",
        "Flare",
        "Touch of Death",
        "Headstone",
        "Enervate",
        "Infuse",
        "Jolt",
        "Jinx",
        "Mind Ravel",
        "Heal",
        "Swift Maneuver",
    ] {
        let mut g = scenario(P);
        let grave = put(&mut g, Q, "Swamp", Zone::Graveyard);
        let land = put(&mut g, P, "Forest", Zone::Battlefield);
        let target = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let hand = put(&mut g, Q, "Island", Zone::Hand);
        let card = put(&mut g, P, name, Zone::Hand);
        let dest = match name {
            "Blessed Wine" => None,
            "Headstone" => Some(Target::Card(grave)),
            "Jinx" => Some(Target::Card(land)),
            "Mind Ravel" | "Touch of Death" => Some(Target::Player(Q)),
            _ => Some(Target::Card(target)),
        };
        if name == "Infuse" {
            g.state.objects[target as usize].tapped = true;
        }
        cast(&mut g, card, dest);
        pass_pair(&mut g);
        if name == "Jolt" {
            act(&mut g, Action::ChooseOptional { accept: true });
        }
        if name == "Jinx" {
            act(
                &mut g,
                Action::ChooseBasicLandType {
                    land_type: BasicLandType::Island,
                },
            );
        }
        if name == "Mind Ravel" && g.legal_actions().contains(&Action::Discard { card: hand }) {
            act(&mut g, Action::Discard { card: hand });
        }
        settle(&mut g);
        match name {
            "Blessed Wine" => assert_eq!(g.state.players[0].life, 21),
            "Touch of Death" => {
                assert_eq!(g.state.players[0].life, 21);
                assert_eq!(g.state.players[1].life, 19);
            }
            "Feral Instinct" => assert_eq!(stats(&g, target), (4, 4)),
            "Fevered Strength" => assert_eq!(stats(&g, target), (5, 3)),
            "Lightning Blow" => assert_eq!(g.keywords(target), Keywords::FIRST_STRIKE),
            "Updraft" => assert_eq!(g.keywords(target), Keywords::FLYING),
            "Flare" => assert_eq!(g.object_view(target).damage, 1),
            "Headstone" => assert_eq!(g.object_view(grave).zone, Zone::Exile),
            "Enervate" | "Jolt" | "Infuse" => {
                assert_eq!(g.object_view(target).tapped, name != "Infuse")
            }
            "Jinx" => assert!(g.has_subtype(land, "Island")),
            "Mind Ravel" => assert_eq!(g.object_view(hand).zone, Zone::Graveyard),
            "Heal" | "Swift Maneuver" => {
                hit(&mut g, target, Target::Card(target), 2);
                assert_eq!(g.object_view(target).damage, i128::from(name == "Heal"));
            }
            _ => unreachable!(),
        }
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::FinishAttackers);
        upkeep(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1, "{name}");
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
    }
}

#[test]
fn changing_land_types_changes_domain_at_resolution() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    put(&mut g, P, "Forest", Zone::Battlefield);
    let change = put(&mut g, P, "Shimmering Mirage", Zone::Hand);
    cast(&mut g, change, Some(Target::Card(land)));
    pass_pair(&mut g);
    apply_raw_and_index(
        &mut g,
        Action::ChooseBasicLandType {
            land_type: BasicLandType::Island,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert!(g.has_subtype(land, "Island"));
    let flames = put(&mut g, P, "Tribal Flames", Zone::Hand);
    cast(&mut g, flames, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
}

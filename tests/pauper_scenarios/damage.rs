use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use crate::flows::{advance, attack, cast_x};
#[test]
fn direct_damage_reaches_only_the_intended_recipients() {
    #[rustfmt::skip]
    let rows=[
("Breath of Malfegor",5,false,0,0,"opp"),
("Desert Sandstorm",1,false,0,0,"creatures"),
("Dry Spell",1,false,0,0,"all"),
("Rain of Embers",1,false,0,0,"all"),
("Dual Shot",1,false,0,0,"two"),
("Fiery Fall",5,false,0,0,""),
("Fires of Undeath",2,true,0,0,""),
("Flame Jet",3,true,0,0,""),
("Flame Rift",4,false,0,0,"both"),
("Geistflame",1,true,0,0,""),
("Heat Ray",3,false,0,0,"X"),
("Marvelous Melee",6,false,0,0,""),
("Morbid Hunger",3,true,3,0,""),
("Puncture Bolt",1,false,0,0,"mark"),
("Rile",1,false,0,1,"trample"),
("Scorching Missile",4,true,0,0,""),
("Soul Shred",3,false,3,0,""),
("Spark Spray",1,true,0,0,""),
("Sparkmage's Gambit",1,false,0,0,"stop"),
("Squall",2,false,0,0,"fly"),
("Staggershock",2,true,0,0,""),
("Sunlance",3,false,0,0,""),
("Taste of Blood",1,true,1,0,""),
("Vampiric Touch",2,true,2,0,""),
    ];
    for (name, amount, player, gain, draw, kind) in rows {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let me = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let them = put(&mut g, P.other(), "Colossal Dreadmaw", Zone::Battlefield);
        let other = put(&mut g, P.other(), "Shivan Dragon", Zone::Battlefield);
        let target = Target::Card(them);
        match kind {
            "X" => cast_x(&mut g, card, 3, &[target]),
            "all" | "both" | "creatures" | "opp" | "fly" => cast(&mut g, card, None),
            "two" | "stop" => announce(&mut g, card, &[target, Target::Card(other)]),
            "trample" => cast(&mut g, card, Some(Target::Card(me))),
            _ => cast(
                &mut g,
                card,
                Some(if player {
                    Target::Player(P.other())
                } else {
                    target
                }),
            ),
        }
        settle(&mut g);
        let all = matches!(kind, "all" | "both");
        let team = matches!(kind, "creatures" | "all");
        assert_eq!(
            g.state.players[0].life,
            20 + gain - if all { amount } else { 0 },
            "{name}"
        );
        assert_eq!(
            g.state.players[1].life,
            20 - if player || all || kind == "opp" {
                amount
            } else {
                0
            },
            "{name}"
        );
        assert_eq!(g.state.players[0].cards_drawn_this_turn, draw, "{name}");
        assert_eq!(
            g.object_view(me).damage,
            if team || kind == "trample" { amount } else { 0 },
            "{name}"
        );
        assert_eq!(
            g.object_view(other).damage,
            if team || matches!(kind, "two" | "fly" | "stop") {
                amount
            } else {
                0
            },
            "{name}"
        );
        if amount == 6 {
            assert_eq!(g.object_view(them).zone, Zone::Graveyard, "{name}");
        } else {
            assert_eq!(
                g.object_view(them).damage,
                if player || matches!(kind, "both" | "opp" | "fly" | "trample") {
                    0
                } else {
                    amount
                },
                "{name}"
            );
        }
        if kind == "trample" {
            assert!(g.keywords(me).contains(Keywords::TRAMPLE));
        }
        if kind == "mark" {
            assert_eq!(stats(&g, them), (5, 5));
        }
        if kind == "stop" {
            attack(&mut g, me);
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            for blocker in [them, other] {
                reject(
                    &mut g,
                    Action::Block {
                        blocker,
                        attacker: me,
                    },
                );
            }
        }
        if name == "Staggershock" {
            assert_eq!(g.object_view(card).zone, Zone::Exile);
        }
    }
}
#[test]
fn instant_removal_and_combat_damage_require_a_live_attacker() {
    for (name, damage, grave) in [
        ("Dragon's Presence", 5, false),
        ("Impeccable Timing", 3, false),
        ("Lens Flare", 5, false),
        ("Sandblast", 5, false),
        ("Second Thoughts", 0, false),
        ("Puncturing Light", 0, true),
        ("Searing Light", 0, true),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let id = put(
            &mut g,
            P,
            if grave {
                "Grizzly Bears"
            } else {
                "Colossal Dreadmaw"
            },
            Zone::Battlefield,
        );
        reject(&mut g, Action::AnnounceCast { card });
        attack(&mut g, id);
        g.state.players[0].mana = [8; 6];
        cast(&mut g, card, Some(Target::Card(id)));
        settle(&mut g);
        if damage > 0 {
            assert_eq!(g.object_view(id).damage, damage, "{name}");
        } else if grave {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        } else {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        }
    }
}

#[test]
fn target_legality_and_alternate_costs_depend_on_the_current_object() {
    for (name, valid, invalid, dest) in [
        ("Doom Blade", "Grizzly Bears", "Bloodghast", Zone::Graveyard),
        (
            "Ghostly Visit",
            "Grizzly Bears",
            "Bloodghast",
            Zone::Graveyard,
        ),
        (
            "Hand of Death",
            "Grizzly Bears",
            "Bloodghast",
            Zone::Graveyard,
        ),
        (
            "Hideous End",
            "Grizzly Bears",
            "Bloodghast",
            Zone::Graveyard,
        ),
        (
            "Chill to the Bone",
            "Grizzly Bears",
            "Ascendant Spirit",
            Zone::Graveyard,
        ),
        (
            "Argivian Restoration",
            "Bone Saw",
            "Grizzly Bears",
            Zone::Battlefield,
        ),
        ("Chronostutter", "Hill Giant", "Forest", Zone::Library),
        ("Into Thin Air", "Bone Saw", "Grizzly Bears", Zone::Hand),
        ("Divine Offering", "Myr Enforcer", "Forest", Zone::Graveyard),
        ("Disembowel", "Grizzly Bears", "Hill Giant", Zone::Graveyard),
        ("Repeal", "Grizzly Bears", "Hill Giant", Zone::Hand),
        ("Fall to Earth", "Grizzly Bears", "Forest", Zone::Exile),
        ("Banish from Edoras", "Grizzly Bears", "Forest", Zone::Exile),
        ("Hawkeye's Shot", "Grizzly Bears", "Forest", Zone::Exile),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let (owner, zone) = if name == "Argivian Restoration" {
            (P, Zone::Graveyard)
        } else {
            (P.other(), Zone::Battlefield)
        };
        let victim = put(&mut g, owner, valid, zone);
        let bad = put(&mut g, owner, invalid, zone);
        if matches!(name, "Banish from Edoras" | "Hawkeye's Shot") {
            let (mut colored, generic) = g.object_view(card).card.cost();
            colored[5] = generic - 2;
            g.state.players[0].mana = colored;
            reject(&mut g, Action::AnnounceCast { card });
            g.state.objects[victim as usize].tapped = true;
        }
        act(&mut g, Action::AnnounceCast { card });
        if matches!(name, "Disembowel" | "Repeal") {
            act(&mut g, Action::ChooseX { value: 2 });
        }
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(bad),
            },
        );
        crate::flows::choose_targets(&mut g, &[Target::Card(victim)]);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, dest, "{name}");
        if name == "Hideous End" {
            assert_eq!(g.state.players[1].life, 18);
        }
        if name == "Divine Offering" {
            assert_eq!(g.state.players[0].life, 27);
        }
        if name == "Repeal" {
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        }
        if name == "Fall to Earth" {
            for p in &g.state.players {
                assert_eq!(p.life, 23);
            }
        }
        if name == "Chronostutter" {
            let lib = &g.state.players[1].library;
            assert_eq!(lib[lib.len() - 2], victim);
        }
    }
}

#[test]
fn targeting_counterspells_distinguish_creatures_and_players() {
    for (name, draw, player) in [
        ("Confound", 1, false),
        ("Intervene", 0, false),
        ("Outwit", 0, true),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let bolt = put(&mut g, P, "Shock", Zone::Hand);
        let object = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        cast(
            &mut g,
            bolt,
            Some(if player {
                Target::Player(P.other())
            } else {
                Target::Card(object)
            }),
        );
        cast(&mut g, card, Some(Target::Spell(bolt)));
        settle(&mut g);
        assert!(g.on_battlefield(object));
        assert_eq!(g.state.players[1].life, 20);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, draw, "{name}");
    }
}

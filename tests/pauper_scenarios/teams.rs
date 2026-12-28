use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use crate::flows::attack;

#[test]
fn team_spells_apply_to_the_right_creatures_and_expire() {
    for (name, p, t, kw, fixture) in [
        ("Burst of Speed", 0, 0, Keywords::HASTE, "Hill Giant"),
        ("Crossbow Ambush", 0, 0, Keywords::REACH, "Hill Giant"),
        ("Mobilize", 0, 0, Keywords::NONE, "Hill Giant"),
        ("Vitalize", 0, 0, Keywords::NONE, "Hill Giant"),
        ("Dramatic Reversal", 0, 0, Keywords::NONE, "Hill Giant"),
        ("Metal Fatigue", 0, 0, Keywords::NONE, "Ornithopter"),
        ("Guardians' Pledge", 2, 2, Keywords::NONE, "Serra Angel"),
        ("Magnetic Flux", 0, 0, Keywords::FLYING, "Myr Enforcer"),
        (
            "In Oketra's Name",
            2,
            1,
            Keywords::NONE,
            "Crow of Dark Tidings",
        ),
        ("Battle Frenzy", 1, 1, Keywords::NONE, "Grizzly Bears"),
        ("Rally the Peasants", 2, 0, Keywords::NONE, "Hill Giant"),
        ("Vampiric Fury", 2, 0, Keywords::FIRST_STRIKE, "Bloodghast"),
        ("War Flare", 2, 1, Keywords::NONE, "Hill Giant"),
        ("Turn the Tide", -2, 0, Keywords::NONE, "Hill Giant"),
    ] {
        let mut g = scenario(P);
        let owner = if name == "Turn the Tide" {
            P.other()
        } else {
            P
        };
        let id = put(&mut g, owner, fixture, Zone::Battlefield);
        let other = put(&mut g, owner.other(), fixture, Zone::Battlefield);
        let plain = put(&mut g, owner, "Hill Giant", Zone::Battlefield);
        let land = put(&mut g, owner, "Forest", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let untap = matches!(
            name,
            "Mobilize" | "Vitalize" | "Dramatic Reversal" | "War Flare"
        );
        for subject in [id, other, plain, land] {
            g.state.objects[subject as usize].tapped = untap;
        }
        let before = stats(&g, id);
        let keywords = g.keywords(id);
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(stats(&g, id), (before.0 + p, before.1 + t), "{name}");
        assert_eq!(stats(&g, other), before, "{name}");
        assert_eq!(g.keywords(id), keywords.union(kw), "{name}");
        assert_eq!(g.keywords(other), keywords, "{name}");
        assert_eq!(g.object_view(id).tapped, name == "Metal Fatigue", "{name}");
        assert_eq!(
            g.object_view(other).tapped,
            untap || name == "Metal Fatigue",
            "{name}"
        );
        assert_eq!(g.object_view(land).tapped, untap, "{name}");
        assert!(!g.object_view(plain).tapped);
        match name {
            "In Oketra's Name" => assert_eq!(stats(&g, plain), (4, 4)),
            "Battle Frenzy" => assert_eq!(stats(&g, plain), (4, 3)),
            "Guardians' Pledge" | "Vampiric Fury" => assert_eq!(stats(&g, plain), (3, 3)),
            _ => {}
        }
        let late = put(&mut g, owner, fixture, Zone::Battlefield);
        assert_eq!(stats(&g, late), before);
        assert_eq!(g.keywords(late), keywords);
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, id), before);
        assert_eq!(g.keywords(id), keywords);
    }
}
#[test]
fn attackers_receive_the_bonus_and_bystanders_do_not() {
    for (name, p, t, kw) in [
        ("Headlong Rush", 0, 0, Keywords::FIRST_STRIKE),
        ("Morale", 1, 1, Keywords::NONE),
        ("Pursue Glory", 2, 0, Keywords::NONE),
        ("Rally the Forces", 1, 0, Keywords::FIRST_STRIKE),
        ("Volcanic Rush", 2, 0, Keywords::TRAMPLE),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let other = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        attack(&mut g, attacker);
        g.state.players[0].mana = [8; 6];
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(stats(&g, attacker), (3 + p, 3 + t), "{name}");
        assert_eq!(g.keywords(attacker), kw);
        assert_eq!(stats(&g, other), (2, 2));
        assert_eq!(g.keywords(other), Keywords::NONE);
    }
}

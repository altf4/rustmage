use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::pass_pair;
use crate::flows::{apply_raw_and_index, cast_x, spree};
const Q: Player = Player::P1;
#[test]
fn counters_use_current_types_spell_targets_and_the_correct_destination() {
    for (name, spell, zone) in [
        ("Nullify", "Pacifism", Some(Zone::Graveyard)),
        ("Nullify", "Grizzly Bears", Some(Zone::Graveyard)),
        ("Nullify", "Shock", None),
        ("Faerie Trickery", "Grizzly Bears", Some(Zone::Exile)),
        ("Faerie Trickery", "Faerie Seer", None),
        ("Faerie Trickery", "Nameless Inversion", None),
        ("Hisoka's Defiance", "Lantern Kami", Some(Zone::Graveyard)),
        ("Hisoka's Defiance", "Lava Spike", Some(Zone::Graveyard)),
        ("Hisoka's Defiance", "Hill Giant", None),
        ("Avoid Fate", "Shock", Some(Zone::Graveyard)),
        ("Avoid Fate", "Pacifism", Some(Zone::Graveyard)),
        ("Avoid Fate", "Lava Spike", None),
        ("Avoid Fate", "Stone Rain", None),
        ("Lapse of Certainty", "Hill Giant", Some(Zone::Library)),
        ("Memory Lapse", "Pacifism", Some(Zone::Library)),
    ] {
        let mut g = scenario(Q);
        let body = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let land = put(&mut g, P, "Forest", Zone::Battlefield);
        let id = put(&mut g, Q, spell, Zone::Hand);
        let answer = put(&mut g, P, name, Zone::Hand);
        let target = match spell {
            "Pacifism" | "Shock" | "Nameless Inversion" => Some(Target::Card(body)),
            "Stone Rain" => Some(Target::Card(land)),
            "Lava Spike" => Some(Target::Player(P)),
            _ => None,
        };
        cast(&mut g, id, target);
        act(&mut g, Action::Pass);
        if let Some(destination) = zone {
            cast(&mut g, answer, Some(Target::Spell(id)));
            if name == "Avoid Fate" {
                let mut moved = g.clone();
                moved.record_control(moved.object_ref(body), Q, None);
                pass_pair(&mut moved);
                assert_eq!(moved.object_view(id).zone, Zone::Stack);
            }
            settle(&mut g);
            assert_eq!(
                g.object_view(id).zone,
                destination,
                "{name} against {spell}"
            );
            if destination == Zone::Library {
                assert_eq!(g.top_library_card(Q), Some(id));
            }
        } else {
            reject(&mut g, Action::AnnounceCast { card: answer });
        }
    }
    for name in ["Lapse of Certainty", "Memory Lapse", "Faerie Trickery"] {
        let mut g = scenario(Q);
        let spell = put(&mut g, Q, "Banefire", Zone::Hand);
        let answer = put(&mut g, P, name, Zone::Hand);
        cast_x(&mut g, spell, 5, &[Target::Player(P)]);
        act(&mut g, Action::Pass);
        cast(&mut g, answer, Some(Target::Spell(spell)));
        settle(&mut g);
        assert_eq!(g.state.players[0].life, 15);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    }
}

#[test]
fn revealed_hands_filter_subtypes_and_morbid_discards_together() {
    for (name, dead) in [
        ("Psychic Spear", false),
        ("Gruesome Discovery", true),
        ("Gruesome Discovery", false),
    ] {
        let mut g = scenario(P);
        if dead {
            let x = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
            let burn = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, burn, Some(Target::Card(x)));
            settle(&mut g);
        }
        let a = put(&mut g, Q, "Lava Spike", Zone::Hand);
        let b = put(&mut g, Q, "Lantern Kami", Zone::Hand);
        let c = put(&mut g, Q, "Hill Giant", Zone::Hand);
        let spell = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(Q)));
        pass_pair(&mut g);
        let pick = |id| Action::ChooseHandCard { object: Some(id) };
        let (first, second) = (pick(g.object_ref(a)), pick(g.object_ref(b)));
        if name == "Psychic Spear" {
            let illegal = pick(g.object_ref(c));
            reject(&mut g, illegal);
            assert!(g.legal_actions().contains(&second));
            apply_raw_and_index(&mut g, first);
        } else if dead {
            apply_raw_and_index(&mut g, first.clone());
            assert_eq!(g.object_view(a).zone, Zone::Hand);
            reject(&mut g, first);
            apply_raw_and_index(&mut g, second);
        } else {
            assert_eq!(g.actor(), Some(Q));
            for card in [a, b] {
                apply_raw_and_index(&mut g, Action::Discard { card });
            }
        }
        settle(&mut g);
        assert_eq!(g.object_view(a).zone, Zone::Graveyard);
        assert_eq!(g.object_view(b).zone == Zone::Hand, name == "Psychic Spear");
        assert_eq!(g.object_view(c).zone, Zone::Hand);
    }
}

#[test]
fn both_charms_select_the_right_player_creature_or_attached_aura() {
    for mode in 0..3 {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Elite Vanguard", Zone::Battlefield);
        let b = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let aura = put(&mut g, P, "Pacifism", Zone::Hand);
        cast(&mut g, aura, Some(Target::Card(b)));
        settle(&mut g);
        let spell = put(&mut g, P, "Piety Charm", Zone::Hand);
        let targets = match mode {
            0 => vec![Target::Card(aura)],
            1 => vec![Target::Card(a)],
            _ => vec![],
        };
        spree(&mut g, spell, mode, &targets);
        settle(&mut g);
        assert_eq!(g.on_battlefield(aura), mode != 0);
        assert_eq!(stats(&g, a), if mode == 1 { (4, 3) } else { (2, 1) });
        assert_eq!(g.keywords(a).contains(Keywords::VIGILANCE), mode == 2);
        assert!(!g.keywords(b).contains(Keywords::VIGILANCE));
        let spell = put(&mut g, P, "Sapphire Charm", Zone::Hand);
        let target = match mode {
            0 => Target::Player(P),
            1 => Target::Card(a),
            _ => Target::Card(b),
        };
        spree(&mut g, spell, mode, &[target]);
        settle(&mut g);
        match mode {
            0 => {
                assert_eq!(g.hand_count(P), 0);
                g.state.step = Step::End;
                pass_pair(&mut g);
                settle(&mut g);
                assert_eq!(g.hand_count(P), 1);
            }
            1 => assert!(g.keywords(a).contains(Keywords::FLYING)),
            _ => {
                assert!(!g.on_battlefield(b));
                assert!(!g.on_battlefield(aura));
            }
        }
    }
}

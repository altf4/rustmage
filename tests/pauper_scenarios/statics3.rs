//! Live color and blocker restrictions, plus limited Aura activations.
use super::permanents::{activate, play};
use crate::flows::{advance, apply_raw_and_index, attack};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn maze_elementals_grant_only_to_currently_multicolored_controlled_creatures() {
    for (name, keyword) in [
        ("Maze Abomination", Keywords::DEATHTOUCH),
        ("Maze Behemoth", Keywords::TRAMPLE),
        ("Maze Glider", Keywords::FLYING),
        ("Maze Rusher", Keywords::HASTE),
        ("Maze Sentinel", Keywords::VIGILANCE),
    ] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, "Deathcult Rogue", Zone::Battlefield);
        let foe = put(&mut g, Q, "Deathcult Rogue", Zone::Battlefield);
        let mono = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let relic = put(&mut g, P, "Palladium Myr", Zone::Battlefield);
        let source = play(&mut g, name, None);
        for card in [source, ally] {
            assert!(g.keywords(card).contains(keyword), "{name}");
        }
        for card in [foe, mono, relic] {
            assert!(!g.keywords(card).contains(keyword), "{name}");
        }
        g.set_color_effects(&[mono], 31, AnimationDuration::EndOfTurn);
        g.set_color_effects(&[ally], 2, AnimationDuration::EndOfTurn);
        assert!(g.keywords(mono).contains(keyword), "{name}");
        assert!(!g.keywords(ally).contains(keyword), "{name}");
        g.move_object(source, Zone::Graveyard);
        assert!(!g.keywords(mono).contains(keyword), "{name}");
    }
}

#[test]
fn ledgewalker_and_scouts_allow_flying_blockers_but_exclude_reach() {
    for name in ["Silhana Ledgewalker", "Treetop Scout", "Treetop Rangers"] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Zone::Battlefield);
        assert_eq!(
            g.keywords(attacker).contains(Keywords::HEXPROOF),
            name == "Silhana Ledgewalker"
        );
        assert!(!g.keywords(attacker).contains(Keywords::FLYING));
        let flying = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
        let ground = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let reach = put(&mut g, Q, "Giant Spider", Zone::Battlefield);
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        for blocker in [ground, reach] {
            reject(&mut g, Action::Block { attacker, blocker });
        }
        apply_raw_and_index(
            &mut g,
            Action::Block {
                attacker,
                blocker: flying,
            },
        );
    }
}

#[test]
fn blocker_filters_use_all_required_types_colors_and_keywords() {
    for (name, allowed, excluded, artifact) in [
        ("Amrou Seekers", "Savannah Lions", "Hill Giant", true),
        ("Skirk Shaman", "Hill Giant", "Savannah Lions", true),
        ("Dread Warlock", "Walking Corpse", "Hill Giant", false),
        (
            "Prowling Nightstalker",
            "Walking Corpse",
            "Hill Giant",
            false,
        ),
        ("Noggle Bandit", "Wall of Wood", "Hill Giant", false),
        (
            "Kor Castigator",
            "Kozilek's Channeler",
            "Universal Automaton",
            true,
        ),
    ] {
        let mut g = scenario(P);
        let attacker = play(&mut g, name, None);
        let yes = put(&mut g, Q, allowed, Zone::Battlefield);
        let no = put(&mut g, Q, excluded, Zone::Battlefield);
        let myr = put(&mut g, Q, "Palladium Myr", Zone::Battlefield);
        assert!(g.can_block_pair(yes, attacker), "{name}");
        assert!(!g.can_block_pair(no, attacker), "{name}");
        assert_eq!(g.can_block_pair(myr, attacker), artifact, "{name}");
        if name == "Kor Castigator" {
            assert!(g.has_subtype(no, "Eldrazi") && g.has_subtype(no, "Scion"));
            assert!(g.has_subtype(yes, "Eldrazi") && !g.has_subtype(yes, "Scion"));
        }
    }
}

#[test]
fn aura_blocker_restrictions_follow_the_bearer_and_end_on_detachment() {
    for (name, bonus, allowed, excluded) in [
        ("Treetop Bracers", (3, 3), "Wind Drake", "Giant Spider"),
        ("Dust Corona", (4, 2), "Giant Spider", "Wind Drake"),
        ("Invisibility", (2, 2), "Wall of Wood", "Hill Giant"),
        ("Seeker", (2, 2), "Savannah Lions", "Hill Giant"),
        ("Seeker", (2, 2), "Palladium Myr", "Hill Giant"),
        (
            "Field of Reality",
            (2, 2),
            "Palladium Myr",
            "Universal Automaton",
        ),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let yes = put(&mut g, Q, allowed, Zone::Battlefield);
        let no = put(&mut g, Q, excluded, Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(stats(&g, unit), bonus, "{name}");
        assert!(g.can_block_pair(yes, unit), "{name}");
        assert!(!g.can_block_pair(no, unit), "{name}");
        assert!(g.can_block_pair(no, other), "{name}");
        if name == "Field of Reality" {
            activate(&mut g, aura, 0, None);
            assert_eq!(g.object_view(aura).zone, Zone::Hand);
        } else {
            g.move_object(aura, Zone::Graveyard);
        }
        assert!(g.can_block_pair(no, unit), "{name}");
        assert_eq!(stats(&g, unit), (2, 2));
    }
}

#[test]
fn soul_kiss_caps_three_paid_activations_and_resets_next_turn() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let card = play(&mut g, "Soul Kiss", Some(Target::Card(unit)));
    for i in 1..=3 {
        activate(&mut g, card, 0, None);
        assert_eq!(g.state.players[P.index()].life, 20 - i);
        assert_eq!(stats(&g, unit), (2 + 2 * i, 2 + 2 * i));
    }
    reject(
        &mut g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    assert_eq!(g.state.players[P.index()].life, 17);
    let turn = g.state.turn;
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.turn > turn && g.state.pending == Pending::Priority
    });
    assert_eq!(stats(&g, unit), (2, 2));
    if g.actor() == Some(Q) {
        act(&mut g, Action::Pass);
    }
    g.state.players[P.index()].mana = [0, 0, 1, 0, 0, 0];
    activate(&mut g, card, 0, None);
    assert_eq!(stats(&g, unit), (4, 4));
    assert_eq!(g.state.players[P.index()].life, 16);
}

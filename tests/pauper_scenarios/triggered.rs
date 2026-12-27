//! Entering, dying, leaving, becoming a target, and end step triggers.
use crate::flows::{announce_activation, resolve, start_step, tokens};
use crate::keywords::{pass_pair, triggered};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

// A creature that has payment alternatives still has to be cast for the
// correct printed cost. Use the first route unless testing specific payments.
pub(super) fn play(g: &mut Game, name: &str) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    act(g, Action::AnnounceCast { card });
    if let Some(choice) = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::ChooseSpellCost { .. }))
    {
        act(g, choice);
    }
    pay(g);
    card
}

#[test]
fn life_changes_use_the_correct_event_and_player() {
    for (name, death, us, them, aimed) in [
        ("Angel of Mercy", false, 3, 0, false),
        ("Anodet Lurker", true, 3, 0, false),
        ("Aven Battle Priest", false, 3, 0, false),
        ("Aven of Enduring Hope", false, 3, 0, false),
        ("Blood-Toll Harpy", false, -1, -1, false),
        ("Bloodhunter Bat", false, 2, -2, true),
        ("Bottle Golems", true, 3, 0, false),
        ("Caustic Hound", true, -4, -4, false),
        ("Centaur Safeguard", true, 3, 0, false),
        ("Deathcurse Ogre", true, -3, -3, false),
        ("Devout Monk", false, 1, 0, false),
        ("Doom's Servo-Guards", false, 2, 0, false),
        ("Filigree Familiar", false, 2, 0, false),
        ("Foul Imp", false, -2, 0, false),
        ("Guardian Automaton", true, 3, 0, false),
        ("Highway Robber", false, 2, -2, true),
        ("Infectious Host", true, 0, -2, true),
        ("Jedit's Dragoons", false, 4, 0, false),
        ("Maggot Carrier", false, -1, -1, false),
        ("Nocturnal Feeder", true, 2, -2, false),
        ("Pierce Strider", false, 0, -3, true),
        ("Rabid Bloodsucker", false, -2, -2, false),
        ("Sell-Sword Brute", true, -2, 0, false),
        ("Serpent Warrior", false, -3, 0, false),
        ("Smoldering Efreet", true, -2, 0, false),
        ("Soulcage Fiend", true, -3, -3, false),
        ("Tarpan", true, 1, 0, false),
    ] {
        let mut g = scenario(P);
        let card = play(&mut g, name);
        if death {
            resolve(&mut g);
            assert_eq!(g.state.players[P.index()].life, 20, "{name}");
            assert_eq!(g.state.players[Q.index()].life, 20, "{name}");
            g.move_object(card, Zone::Graveyard);
        }
        let target = aimed.then_some(Target::Player(Q));
        triggered(&mut g, target.as_slice());
        assert_eq!(g.state.players[P.index()].life, 20 + us, "{name}");
        assert_eq!(g.state.players[Q.index()].life, 20 + them, "{name}");
        if name == "Doom's Servo-Guards" {
            assert_eq!(g.state.players[P.index()].library.len(), 6);
        }
        if name == "Filigree Familiar" {
            g.move_object(card, Zone::Graveyard);
            resolve(&mut g);
            assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
        }
    }
}

#[test]
fn drawing_and_milling_respect_the_event_and_recipient() {
    for (name, exit, ours, theirs, draws, aimed) in [
        ("Baleful Strix", false, 1, 0, 1, false),
        ("Armored Skaab", false, 4, 0, 0, false),
        ("Aven Fisher", true, 1, 0, 1, false),
        ("Clockwork Fox", true, 2, 1, 2, false),
        ("First-Sphere Gargantua", false, 1, 0, 1, false),
        ("Ithilien Kingfisher", true, 1, 0, 1, false),
        ("Jeskai Sage", true, 1, 0, 1, false),
        ("Kingfisher", true, 1, 0, 1, false),
        ("Laboratory Brute", false, 4, 0, 0, false),
        ("Merrow Witsniper", false, 0, 1, 0, true),
        ("Messenger Drake", true, 1, 0, 1, false),
        ("Necromancer's Assistant", false, 3, 0, 0, false),
        ("Oculus", true, 1, 0, 1, false),
        ("Palace Familiar", true, 1, 0, 1, false),
        ("Returned Reveler", true, 3, 3, 0, false),
        ("Riptide Crab", true, 1, 0, 1, false),
        ("Rotcrown Ghoul", true, 0, 5, 0, true),
        ("Runewing", true, 1, 0, 1, false),
        ("Screeching Skaab", false, 2, 0, 0, false),
        ("Sibsig Host", false, 3, 3, 0, false),
        ("Soaring Show-Off", false, 1, 1, 1, false),
        ("Sultai Skullkeeper", false, 2, 0, 0, false),
        ("Surveilling Sprite", true, 1, 0, 1, false),
        ("Wailing Ghoul", false, 2, 0, 0, false),
    ] {
        let mut g = scenario(P);
        let id = play(&mut g, name);
        if exit {
            resolve(&mut g);
            assert_eq!(g.state.players[P.index()].library.len(), 8);
            g.move_object(
                id,
                if name == "Clockwork Fox" {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                },
            );
        }
        triggered(&mut g, aimed.then_some(Target::Player(Q)).as_slice());
        assert_eq!(g.state.players[P.index()].library.len(), 8 - ours, "{name}");
        assert_eq!(
            g.state.players[Q.index()].library.len(),
            8 - theirs,
            "{name}"
        );
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            draws,
            "{name}"
        );
        assert_eq!(
            g.state.players[Q.index()].cards_drawn_this_turn,
            u64::from(matches!(name, "Soaring Show-Off" | "Clockwork Fox"))
        );
        if name == "First-Sphere Gargantua" {
            assert_eq!(g.state.players[P.index()].life, 19);
            g.move_object(id, Zone::Graveyard);
            g.state.players[P.index()].mana = [0, 0, 1, 0, 0, 2];
            announce_activation(&mut g, id, 0);
            pay(&mut g);
            resolve(&mut g);
            assert_eq!(g.state.players[P.index()].life, 18);
            assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
            assert!(g.object_view(id).exile_on_exit);
        }
    }
}

#[test]
fn mana_is_added_on_resolution() {
    for (name, production, death) in [
        ("Burning-Tree Emissary", [0, 0, 0, 1, 1, 0], false),
        ("Akki Rockspeaker", [0, 0, 0, 1, 0, 0], false),
        ("Cathodion", [0, 0, 0, 0, 0, 3], true),
        ("Myr Moonvessel", [0, 0, 0, 0, 0, 1], true),
        ("Quirion Sentinel", [0, 0, 1, 0, 0, 0], false),
    ] {
        let mut g = scenario(P);
        let id = play(&mut g, name);
        g.state.players[P.index()].mana = [0; 6];
        if death {
            resolve(&mut g);
            assert_eq!(g.state.players[P.index()].mana, [0; 6]);
            g.move_object(id, Zone::Graveyard);
        }
        if name == "Quirion Sentinel" {
            pass_pair(&mut g);
            pass_pair(&mut g);
            for i in 0..5 {
                let mut choice = [0; 6];
                choice[i] = 1;
                assert!(
                    g.legal_actions()
                        .contains(&Action::ChooseMana { production: choice })
                );
            }
            act(&mut g, Action::ChooseMana { production });
        }
        resolve(&mut g);
        assert_eq!(g.state.players[P.index()].mana, production, "{name}");
    }
}

#[test]
fn tokens_appear_on_the_right_side_of_a_zone_change() {
    for (name, recipe, when_in, when_out) in [
        ("Aspiring Aeronaut", 5266, 1, 0),
        ("Attended Knight", 5318, 1, 0),
        ("Beetleback Chief", 5324, 2, 0),
        ("Brandywine Farmer", 5246, 1, 1),
        ("Byway Courier", 5296, 0, 1),
        ("Doomed Traveler", 5342, 0, 1),
        ("Dread Drone", 13274, 2, 0),
        ("Elgaud Inquisitor", 5342, 0, 1),
        ("Emrakul's Hatcher", 13274, 3, 0),
        ("Filigree Crawler", 5266, 0, 1),
        ("Grixis Slavedriver", 5258, 0, 1),
        ("Jewel-Eyed Cobra", 5302, 0, 1),
        ("Kozilek's Predator", 13274, 2, 0),
        ("Nest Invader", 13274, 1, 0),
        ("Paladin of the Bloodstained", 5575, 1, 0),
        ("Prosperous Pirates", 5302, 2, 0),
        ("Seller of Songbirds", 5237, 1, 0),
        ("Symbiotic Beast", 5249, 0, 4),
        ("Symbiotic Elf", 5249, 0, 2),
        ("Twin-Silk Spider", 8115, 1, 0),
        ("Voice of the Provinces", 5254, 1, 0),
        ("Wakandan Shield Guard", 5318, 1, 0),
    ] {
        let mut g = scenario(P);
        let id = play(&mut g, name);
        resolve(&mut g);
        let token = Card::from_catalogue_id(recipe);
        assert_eq!(tokens(&g, P, token).len(), when_in, "{name}");
        g.move_object(id, Zone::Graveyard);
        resolve(&mut g);
        assert_eq!(tokens(&g, P, token).len(), when_in + when_out, "{name}");
        assert!(tokens(&g, Q, token).is_empty());
        if name == "Grixis Slavedriver" {
            g.state.players[P.index()].mana = [0, 0, 1, 0, 0, 3];
            announce_activation(&mut g, id, 0);
            pay(&mut g);
            resolve(&mut g);
            assert!(g.object_view(id).exile_on_exit);
            g.state.step = Step::Main2;
            pass_pair(&mut g);
            resolve(&mut g);
            assert_eq!(g.object_view(id).zone, Zone::Exile);
            assert_eq!(tokens(&g, P, token).len(), 2);
        }
    }
}

#[test]
fn end_step_applies_even_on_opposing_turns() {
    for (name, zone) in [
        ("Arc Runner", Zone::Graveyard),
        ("Spark Elemental", Zone::Graveyard),
        ("Glitterfang", Zone::Hand),
        ("Viashino Sandscout", Zone::Hand),
        ("Lightning Shrieker", Zone::Library),
    ] {
        let mut g = scenario(Q);
        let id = put(&mut g, P, name, Zone::Battlefield);
        start_step(&mut g, Step::End);
        resolve(&mut g);
        assert_eq!(g.object_view(id).zone, zone, "{name}");
    }
}

#[test]
fn being_targeted_resolves_before_the_spell() {
    for name in [
        "Cephalid Aristocrat",
        "Gossamer Phantasm",
        "Illusionary Servant",
        "Petrahydrox",
        "Phantasmal Bear",
        "Phantasmal Dreadmaw",
        "Phantom Beast",
        "Skulking Fugitive",
        "Skulking Ghost",
        "Tar Pit Warrior",
        "Task Force",
        "Retromancer",
        "Mossdog",
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, Q, name, Zone::Battlefield);
        let shock = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(id)));
        pass_pair(&mut g);
        assert_eq!(g.object_view(shock).zone, Zone::Stack);
        match name {
            "Cephalid Aristocrat" => assert_eq!(g.state.players[Q.index()].library.len(), 6),
            "Petrahydrox" => assert_eq!(g.object_view(id).zone, Zone::Hand),
            "Task Force" => assert_eq!(stats(&g, id), (1, 6)),
            "Retromancer" => assert_eq!(g.state.players[P.index()].life, 17),
            "Mossdog" => assert_eq!(g.object_view(id).counters.plus_one, 1),
            _ => assert_eq!(g.object_view(id).zone, Zone::Graveyard, "{name}"),
        }
        resolve(&mut g);
    }
}

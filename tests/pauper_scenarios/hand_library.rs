use crate::support::*;
use rustmage_core::engine::*;
const P: Player = Player::P0;

use super::combat_spells::play;
use super::keywords::{pass_pair, pay_activation};
#[test]
fn hand_library_and_life_effects_reach_the_correct_players() {
    #[rustfmt::skip]
    let cases=[
("Lórien Revealed",false,3,0,0,0,0,0,0,0,0,0),
("Thoughtcast",false,2,0,0,0,0,0,0,0,0,0),
("Mental Note",false,1,0,0,0,2,0,0,0,0,0),
("Thought Scour",true,1,0,0,0,0,2,0,0,0,0),
("Faithless Looting",false,2,0,0,0,0,0,2,0,0,0),
("Explore",false,1,0,0,0,0,0,0,0,0,0),
("Atrocious Experiment",true,0,2,0,-2,0,2,0,0,0,0),
("Brilliant Plan",false,3,0,0,0,0,0,0,0,0,0),
("Reverse Engineer",false,3,0,0,0,0,0,0,0,0,0),
("Bump in the Night",true,0,0,0,-3,0,0,0,0,0,0),
("Catalog",false,2,0,0,0,0,0,1,0,0,0),
("Compelling Argument",true,0,0,0,0,0,5,0,0,0,0),
("Contingency Plan",false,0,0,0,0,0,0,0,0,0,5),
("Taigam's Scheming",false,0,0,0,0,0,0,0,0,0,5),
("Dangerous Wager",false,2,0,0,0,0,0,4,0,0,0),
("Deception",true,0,0,0,0,0,0,0,2,0,0),
("Delirium Skeins",false,0,0,0,0,0,0,3,3,0,0),
("Dream Twist",true,0,0,0,0,0,3,0,0,0,0),
("Faithless Salvaging",false,1,0,0,0,0,0,1,0,0,0),
("Fill with Fright",true,0,0,0,0,0,0,0,2,2,0),
("Healing Hands",true,1,0,0,4,0,0,0,0,0,0),
("Hieroglyphic Illumination",false,2,0,0,0,0,0,0,0,0,0),
("Last Caress",true,1,0,1,-1,0,0,0,0,0,0),
("Memory Sluice",true,0,0,0,0,0,4,0,0,0,0),
("Mental Journey",false,3,0,0,0,0,0,0,0,0,0),
("Mind Knives",true,0,0,0,0,0,0,0,1,0,0),
("Mind Sculpt",true,0,0,0,0,0,7,0,0,0,0),
("Natural Spring",true,0,0,0,8,0,0,0,0,0,0),
("Night's Whisper",false,2,0,-2,0,0,0,0,0,0,0),
("Succumb to Temptation",false,2,0,-2,0,0,0,0,0,0,0),
("Obsessive Search",false,1,0,0,0,0,0,0,0,0,0),
("Pilfered Plans",true,2,0,0,0,0,2,0,0,0,0),
("Pirate's Prize",false,2,0,0,0,0,0,0,0,0,0),
("Purge the Profane",true,0,0,2,0,0,0,0,2,0,0),
("Rakshasa's Secret",true,0,0,0,0,2,0,0,2,0,0),
("Reach Through Mists",false,1,0,0,0,0,0,0,0,0,0),
("Rejuvenate",false,0,0,6,0,0,0,0,0,0,0),
("Scour All Possibilities",false,1,0,0,0,0,0,0,0,2,0),
("Serum Visions",false,1,0,0,0,0,0,0,0,2,0),
("Soothing Balm",true,0,0,0,5,0,0,0,0,0,0),
("Specter's Wail",true,0,0,0,0,0,0,0,1,0,0),
("Sylvan Bounty",true,0,0,0,8,0,0,0,0,0,0),
("Tasigur's Cruelty",false,0,0,0,0,0,0,0,2,0,0),
("Unnerve",false,0,0,0,0,0,0,0,2,0,0),
("Tome Scour",true,0,0,0,0,0,5,0,0,0,0),
("Unburden",true,0,0,0,0,0,0,0,2,0,0),
("Unhinge",true,1,0,0,0,0,0,0,1,0,0),
("Vision Skeins",false,2,2,0,0,0,0,0,0,0,0),
("Wistful Thinking",true,0,2,0,0,0,0,0,4,0,0),
    ];
    for (
        name,
        target,
        draw,
        their_draw,
        hp,
        their_hp,
        mill,
        their_mill,
        discard,
        their_discard,
        scry,
        surveil,
    ) in cases
    {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Hand);
        for owner in [P, P.other()] {
            for _ in 0..4 {
                put(&mut g, owner, "Island", Zone::Hand);
            }
        }
        if name == "Thoughtcast" {
            for _ in 0..4 {
                put(&mut g, P, "Bone Saw", Zone::Battlefield);
            }
            g.state.players[0].mana = [0, 1, 0, 0, 0, 0];
        }
        if target {
            play(&mut g, source, Target::Player(P.other()));
        } else {
            cast(&mut g, source, None);
        }
        pass_pair(&mut g);
        let mut arranged = 0;
        for _ in 0..24 {
            if g.state.pending == Pending::Priority {
                break;
            }
            if let Some(choice) = g.observe(P).library_choice {
                assert!(g.observe(P.other()).library_choice.is_none());
                assert_eq!(choice.surveil, surveil > 0, "{name}");
                arranged += 1;
                choose(&mut g, |a| {
                    matches!(
                        a,
                        Action::ArrangeLibrary {
                            destination: LibraryDestination::Top,
                            ..
                        }
                    )
                });
            } else {
                choose(&mut g, |a| matches!(a, Action::Discard { .. }));
            }
        }
        settle(&mut g);
        assert_eq!(arranged, scry + surveil, "{name}");
        for (i, cards, health, milled, lost) in [
            (0, draw, hp, mill, discard),
            (1, their_draw, their_hp, their_mill, their_discard),
        ] {
            let p = &g.state.players[i];
            assert_eq!(p.life, 20 + health, "{name}");
            assert_eq!(p.cards_drawn_this_turn, cards, "{name}");
            assert_eq!(p.library.len() + milled + cards as usize, 8, "{name}");
            let hand = g
                .state
                .objects
                .iter()
                .filter(|o| o.owner.index() == i && o.zone == Zone::Hand)
                .count();
            assert_eq!(hand + lost, 4 + cards as usize, "{name}");
        }
        if name == "Explore" {
            assert_eq!(g.state.players[0].extra_land_plays_remaining, 1);
        }
        if name == "Pirate's Prize" {
            assert_eq!(crate::flows::tokens(&g, P, crate::flows::TREASURE).len(), 1);
        }
        if name == "Faithless Salvaging" {
            assert_eq!(g.object_view(source).zone, Zone::Exile);
        }
    }
}
#[test]
fn landcycling_spells_search_for_the_printed_type() {
    for (name, payment, kind) in [
        ("Lórien Revealed", [0, 0, 0, 0, 0, 1], "Island"),
        ("Mental Journey", [0, 1, 0, 0, 0, 1], "Plains"),
        ("Sylvan Bounty", [0, 0, 0, 0, 1, 1], "Plains"),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Hand);
        let hit = put(&mut g, P, kind, Zone::Library);
        let miss = put(
            &mut g,
            P,
            if name == "Lórien Revealed" {
                "Forest"
            } else {
                "Grizzly Bears"
            },
            Zone::Library,
        );
        pay_activation(&mut g, source, 0, payment, None);
        pass_pair(&mut g);
        reject(&mut g, Action::ChooseSearch { card: miss });
        act(&mut g, Action::ChooseSearch { card: hit });
        if g.legal_actions().contains(&Action::FinishSearch) {
            act(&mut g, Action::FinishSearch);
        }
        settle(&mut g);
        assert_eq!(g.object_view(hit).zone, Zone::Hand, "{name}");
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    }
}

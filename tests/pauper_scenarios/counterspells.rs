use crate::support::*;
use rustmage_core::engine::*;
const P: Player = Player::P0;

use crate::flows::{cast_x, checkpoint};
#[test]
fn counterspells_respect_spell_type_payment_and_secondary_effects() {
    #[rustfmt::skip]
    let cases=[
("Dispel","Angel's Mercy",0,"",false),
("Envelop","Sacred Nectar",0,"",false),
("Artifact Blast","Bone Saw",0,"",false),
("Extinguish","Sacred Nectar",0,"",false),
("Flash Counter","Angel's Mercy",0,"",false),
("Force Spike","Grizzly Bears",1,"",false),
("Mana Leak","Grizzly Bears",3,"",false),
("Mana Tithe","Grizzly Bears",1,"",false),
("Mindstatic","Grizzly Bears",6,"",false),
("Metallic Rebuke","Grizzly Bears",3,"",false),
("Condescend","Grizzly Bears",3,"scry2",true),
("Contradict","Grizzly Bears",0,"draw",false),
("Countervailing Winds","Grizzly Bears",3,"",false),
("Deny Entry","Grizzly Bears",0,"rummage",false),
("Disrupt","Angel's Mercy",1,"draw",false),
("Dissolve","Grizzly Bears",0,"scry1",false),
("Dream Fracture","Grizzly Bears",0,"both",false),
("Fuel for the Cause","Grizzly Bears",0,"prolif",false),
("Logic Knot","Grizzly Bears",3,"",true),
("Miscalculation","Grizzly Bears",2,"",false),
("Offering to Asha","Grizzly Bears",4,"life4",false),
("Overrule","Grizzly Bears",3,"lifex",true),
("Psychic Barrier","Grizzly Bears",0,"lose",false),
("Rakshasa's Disdain","Grizzly Bears",3,"",false),
("Revolutionary Rebuff","Grizzly Bears",2,"",false),
("Runeboggle","Grizzly Bears",1,"draw",false),
("Scatter Arc","Sacred Nectar",0,"draw",false),
("Spell Blast","Stone Rain",0,"",true),
("Spell Snip","Grizzly Bears",1,"",false),
("Stymied Hopes","Grizzly Bears",1,"scry1",false),
("Thoughtbind","Grizzly Bears",0,"",false),
("Turn Aside","Unsummon",0,"",false),
    ];
    let q = P.other();
    for (name, spell, tax, bonus, x) in cases {
        let mut g = scenario(q);
        let card = put(&mut g, P, name, Zone::Hand);
        let subject = put(&mut g, q, spell, Zone::Hand);
        let land = put(&mut g, P, "Forest", Zone::Battlefield);
        let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let toss = put(&mut g, P, "Plains", Zone::Hand);
        for _ in 0..3 {
            put(&mut g, P, "Island", Zone::Graveyard);
        }
        let target = match spell {
            "Stone Rain" => Some(Target::Card(land)),
            "Unsummon" => Some(Target::Card(bear)),
            _ => None,
        };
        cast(&mut g, subject, target);
        act(&mut g, Action::Pass);
        if x {
            cast_x(&mut g, card, 3, &[Target::Spell(subject)]);
        } else {
            cast(&mut g, card, Some(Target::Spell(subject)));
        }
        if tax > 0 {
            g.state.players[1].mana = [0, 0, 0, 0, 0, tax];
            checkpoint(&mut g, Action::DeclineResolutionMana);
            let mut paying = g.clone();
            reject(
                &mut paying,
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, tax - 1],
                },
            );
            act(
                &mut paying,
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, tax],
                },
            );
            assert_eq!(paying.state.players[1].mana, [0; 6], "{name}");
            assert_eq!(paying.object_view(subject).zone, Zone::Stack, "{name}");
            if bonus == "scry1" || bonus == "scry2" {
                assert!(paying.observe(P).library_choice.is_some());
            } else {
                settle(&mut paying);
                if spell == "Grizzly Bears" {
                    assert_eq!(
                        paying.object_view(subject).zone,
                        Zone::Battlefield,
                        "{name}"
                    );
                }
                if bonus == "draw" {
                    assert_eq!(paying.state.players[0].cards_drawn_this_turn, 1, "{name}");
                }
            }
            act(&mut g, Action::DeclineResolutionMana);
        }
        match bonus {
            "scry1" | "scry2" => {
                crate::flows::advance(&mut g, |g| g.observe(P).library_choice.is_some());
                let count = if bonus == "scry1" { 1 } else { 2 };
                assert_eq!(g.observe(P).library_choice.unwrap().remaining.len(), count);
                for _ in 0..count {
                    choose(&mut g, |a| {
                        matches!(
                            a,
                            Action::ArrangeLibrary {
                                destination: LibraryDestination::Top,
                                ..
                            }
                        )
                    });
                }
            }
            "prolif" => {
                checkpoint(&mut g, Action::FinishProliferate);
                act(&mut g, Action::FinishProliferate);
            }
            "rummage" => {
                checkpoint(&mut g, Action::Discard { card: toss });
                act(&mut g, Action::Discard { card: toss });
            }
            _ => {}
        }
        settle(&mut g);
        assert_eq!(g.object_view(subject).zone, Zone::Graveyard, "{name}");
        assert_eq!(g.object_view(land).zone, Zone::Battlefield);
        assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
        assert_eq!(
            g.state.players[0].life,
            match bonus {
                "life4" => 24,
                "lifex" => 23,
                _ => 20,
            },
            "{name}"
        );
        assert_eq!(
            g.state.players[1].life,
            if bonus == "lose" { 19 } else { 20 },
            "{name}"
        );
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if matches!(bonus, "draw" | "both" | "rummage") {
                1
            } else {
                0
            },
            "{name}"
        );
        assert_eq!(
            g.state.players[1].cards_drawn_this_turn,
            if bonus == "both" { 1 } else { 0 },
            "{name}"
        );
    }
}

#[test]
fn wrong_spell_type_prevents_announcement() {
    for (name, spell) in [
        ("Envelop", "Grizzly Bears"),
        ("Dispel", "Bone Saw"),
        ("Scatter Arc", "Grizzly Bears"),
        ("Revolutionary Rebuff", "Bone Saw"),
        ("Thoughtbind", "Shivan Dragon"),
        ("Turn Aside", "Grizzly Bears"),
    ] {
        let mut g = scenario(P.other());
        let card = put(&mut g, P, name, Zone::Hand);
        let subject = put(&mut g, P.other(), spell, Zone::Hand);
        cast(&mut g, subject, None);
        act(&mut g, Action::Pass);
        reject(&mut g, Action::AnnounceCast { card });
    }
}

#[test]
fn spell_blast_x_is_the_live_spells_mana_value() {
    let mut g = scenario(P.other());
    let source = put(&mut g, P, "Spell Blast", Zone::Hand);
    let subject = put(&mut g, P.other(), "Grizzly Bears", Zone::Hand);
    cast(&mut g, subject, None);
    act(&mut g, Action::Pass);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: source });
    g.state.players[0].mana[5] = 4;
    crate::flows::apply_raw_and_index(&mut g, Action::AnnounceCast { card: source });
    reject(&mut g, Action::ChooseX { value: 1 });
    reject(&mut g, Action::ChooseX { value: 3 });
    crate::flows::apply_raw_and_index(&mut g, Action::ChooseX { value: 2 });
    crate::flows::choose_targets(&mut g, &[Target::Spell(subject)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(subject).zone, Zone::Graveyard);
}

#[test]
fn spell_blast_counts_x_in_the_spell_on_the_stack() {
    let mut g = scenario(P.other());
    let source = put(&mut g, P, "Spell Blast", Zone::Hand);
    let subject = put(&mut g, P.other(), "Stream of Life", Zone::Hand);
    cast_x(&mut g, subject, 3, &[Target::Player(P.other())]);
    act(&mut g, Action::Pass);
    crate::flows::apply_raw_and_index(&mut g, Action::AnnounceCast { card: source });
    for value in [1, 3, 5] {
        reject(&mut g, Action::ChooseX { value });
    }
    crate::flows::apply_raw_and_index(&mut g, Action::ChooseX { value: 4 });
    crate::flows::choose_targets(&mut g, &[Target::Spell(subject)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 20);
    assert_eq!(g.object_view(subject).zone, Zone::Graveyard);
}

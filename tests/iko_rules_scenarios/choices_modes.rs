//! Independent target roles across modes and player/creature effects.
use super::choices_common::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const FIELD: TargetRule = object(TargetZone::Battlefield, 1, 0);
const GRAVE: TargetRule = object(TargetZone::Graveyard, 1, 0);
const fn species(base: &'static TargetRule, human: bool) -> TargetSpec {
    TargetSpec::one(TargetRule::Filtered {
        base,
        predicate: if human {
            &TargetPredicate::Subtype("Human")
        } else {
            &TargetPredicate::WithoutSubtype("Human")
        },
    })
}
const BOOST: Instruction = Instruction::Grow {
    subject: Subject::Targets,
    power: 1,
    toughness: 1,
};
const SHIELD: Instruction = Instruction::GrantKeywords {
    subject: Subject::Targets,
    keywords: Keywords::INDESTRUCTIBLE,
};
const PROTECT: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Human",
            targets: TargetPlan::Single(species(&FIELD, true)),
            program: &[BOOST, SHIELD],
        },
        SpellMode {
            text: "Other creature",
            targets: TargetPlan::Single(species(&FIELD, false)),
            program: &[BOOST, SHIELD],
        },
        SpellMode {
            text: "Both",
            targets: TargetPlan::Groups(&[species(&FIELD, true), species(&FIELD, false)]),
            program: &[BOOST, SHIELD, Instruction::SelectGroup(1), BOOST, SHIELD],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
const RECOVER: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Human",
            targets: TargetPlan::Single(species(&GRAVE, true)),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Other creature",
            targets: TargetPlan::Single(species(&GRAVE, false)),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Both",
            targets: TargetPlan::Groups(&[species(&GRAVE, true), species(&GRAVE, false)]),
            program: &[Instruction::ReturnAllTargetsToHand],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

fn select(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn creature_type_modes_check_the_right_player_and_revalidate_each_incarnation() {
    for (rules, zone) in [(&PROTECT, Zone::Battlefield), (&RECOVER, Zone::Graveyard)] {
        let _fixture = fixture_rules::activate(&[(Card::Divination, rules)]);
        for mode in 0..=2 {
            let p = Player::P1;
            let mut g = scenario(p);
            let spell = put(&mut g, p, "Divination", Zone::Hand);
            let human = put(&mut g, p, "Novice Inspector", zone);
            let all_types = put(&mut g, p, "Three Tree Mascot", zone);
            let bear = put(&mut g, p, "Grizzly Bears", zone);
            let theirs = put(&mut g, p.other(), "Novice Inspector", zone);
            let wrong_zone = put(
                &mut g,
                p,
                "Grizzly Bears",
                if zone == Zone::Battlefield {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                },
            );
            act(&mut g, Action::AnnounceCast { card: spell });
            branch(&mut g, Action::ChooseMode { mode });
            if mode != 1 {
                reject(&mut g, select(bear));
                reject(&mut g, select(theirs));
                assert!(g.legal_actions().contains(&select(all_types)));
                act(&mut g, select(human));
            }
            if mode != 0 {
                reject(&mut g, select(all_types));
                reject(&mut g, select(wrong_zone));
                branch(&mut g, select(bear));
            }
            pay(&mut g);
            if mode == 2 {
                let mut changed = g.clone();
                changed.move_object(human, Zone::Exile);
                changed.move_object(human, zone);
                settle(&mut changed);
                assert_eq!(changed.object_view(human).zone, zone);
                assert!(!changed.keywords(human).contains(Keywords::INDESTRUCTIBLE));
                if zone == Zone::Battlefield {
                    assert_eq!(stats(&changed, bear), (3, 3));
                } else {
                    assert_eq!(changed.object_view(bear).zone, Zone::Hand);
                }
            }
            settle(&mut g);
            for (id, chosen) in [
                (human, mode != 1),
                (bear, mode != 0),
                (all_types, false),
                (theirs, false),
            ] {
                if zone == Zone::Graveyard {
                    assert_eq!(
                        g.object_view(id).zone,
                        if chosen { Zone::Hand } else { zone }
                    );
                } else {
                    assert_eq!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE), chosen);
                }
            }
            if zone == Zone::Battlefield {
                assert_eq!(stats(&g, human), if mode != 1 { (2, 3) } else { (1, 2) });
                g.finish_cleanup();
                assert_eq!(stats(&g, human), (1, 2));
                assert!(!g.keywords(bear).contains(Keywords::INDESTRUCTIBLE));
            }
        }
    }
}

const GROUPS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[
            Instruction::GainLife(PlayerSet::Targeted, 5),
            Instruction::SelectGroup(1),
            Instruction::Damage(5),
            Instruction::Draw(PlayerSet::Controller, 5),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn player_and_damage_roles_may_overlap_and_drawing_survives_a_missing_recipient() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &GROUPS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, select(giant));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    for recipient in [p, p.other()] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::ChooseTarget {
                target: Target::Player(recipient),
            },
        );
        pay(&mut child);
        settle(&mut child);
        assert_eq!(child.state.players[p.index()].life_gained_this_turn, 5);
        assert_eq!(
            child.state.players[p.other().index()].life_gained_this_turn,
            0
        );
        assert_eq!(
            child.state.players[recipient.index()].life_lost_this_turn,
            5
        );
        assert_eq!(child.hand_count(p), 5);
    }
    act(&mut g, select(giant));
    pay(&mut g);
    let mut changed = g.clone();
    changed.move_object(giant, Zone::Exile);
    settle(&mut changed);
    assert_eq!(changed.state.players[p.index()].life_gained_this_turn, 5);
    assert_eq!(changed.hand_count(p), 5);
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(p), 5);
}

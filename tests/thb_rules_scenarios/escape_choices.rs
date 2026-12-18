//! Different restrictions for the two zones of a shared choice, and modal target counts.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[
            Instruction::ExileRevealedNonlandOrAnyGraveyardCard,
            Instruction::LoseLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn hand_land_is_revealed_but_only_graveyard_land_can_be_exiled() {
    let _scope = fixture_rules::activate(&[(Card::Shock, &EXILE)]);
    let p = Player::P1;
    for available in [false, true] {
        let mut g = scenario(p);
        let hand_land = put(&mut g, p.other(), "Forest", Zone::Hand);
        let own = put(&mut g, p, "Forest", Zone::Graveyard);
        let pair = available.then(|| {
            [
                put(&mut g, p.other(), "Hill Giant", Zone::Hand),
                put(&mut g, p.other(), "Island", Zone::Graveyard),
            ]
        });
        let card = put(&mut g, p, "Shock", Zone::Hand);
        branch(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p),
            },
        );
        aim(&mut g, Target::Player(p.other()));
        pay(&mut g);
        assert!(!g.observe(p).known_hand.contains(&g.object_ref(hand_land)));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        for viewer in [p, p.other()] {
            let view = g.observe(viewer);
            assert!(view.known_hand.contains(&g.object_ref(hand_land)));
            if let Some(ids) = pair {
                let choice = view.hand_choice.unwrap();
                assert_eq!(choice.candidates, ids.map(|id| g.object_ref(id)));
                assert_eq!(choice.required, 1);
                assert!(!choice.optional);
            } else {
                assert!(view.hand_choice.is_none());
            }
        }
        if let Some(ids) = pair {
            for object in [None, Some(g.object_ref(hand_land)), Some(g.object_ref(own))] {
                reject(&mut g, Action::ChooseHandCard { object });
            }
            for id in ids {
                let mut child = g.clone();
                branch(
                    &mut child,
                    Action::ChooseHandCard {
                        object: Some(g.object_ref(id)),
                    },
                );
                settle(&mut child);
                assert_eq!(child.object_view(id).zone, Zone::Exile);
                assert_eq!(child.object_view(hand_land).zone, Zone::Hand);
                assert_eq!(child.state.players[p.index()].life, 19);
            }
        } else {
            assert_eq!(g.state.players[p.index()].life, 19);
        }
    }
}

const MULTIPLE: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Gain X life.",
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::ChosenX,
            )],
        },
        SpellMode {
            text: "Exile up to twice X target cards from graveyards.",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: usize::MAX,
            }),
            program: &[
                Instruction::UpToTargets(AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                }),
                Instruction::ExileGraveTargets,
            ],
        },
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn modal_x_rebinds_zero_to_twice_x_exact_targets_across_both_graveyards() {
    let _scope = fixture_rules::activate(&[(Card::Shock, &MULTIPLE)]);
    let p = Player::P0;
    for (value, selected) in [(0, 0), (1, 1), (1, 2), (2, 4)] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0, 0, 0, 3, 0, 0];
        let ids = [p, p.other(), p, p.other(), p]
            .map(|owner| put(&mut g, owner, "Forest", Zone::Graveyard));
        let card = put(&mut g, p, "Shock", Zone::Hand);
        branch(&mut g, Action::AnnounceCast { card });
        branch(&mut g, Action::ChooseMode { mode: 1 });
        branch(&mut g, Action::ChooseX { value });
        let target = |id| Action::ChooseTarget {
            target: Target::Card(id),
        };
        for &id in &ids[..selected] {
            branch(&mut g, target(id));
            reject(&mut g, target(id));
        }
        if selected as u32 == 2 * value {
            reject(&mut g, target(ids[selected]));
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            branch(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        if selected > 1 {
            g.move_object(ids[0], Zone::Hand);
            g.move_object(ids[0], Zone::Graveyard);
        }
        settle(&mut g);
        for (i, id) in ids.into_iter().enumerate() {
            let valid = i < selected && (selected == 1 || i != 0);
            assert_eq!(
                g.object_view(id).zone,
                if valid { Zone::Exile } else { Zone::Graveyard }
            );
        }
    }
}

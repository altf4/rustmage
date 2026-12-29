use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const X_SPELL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::ChosenX,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn self_cast_trigger_keeps_the_announced_x_if_the_creature_spell_is_countered() {
    let printed = Card::from_name("Shivan Devastator").unwrap();
    let _r = fixture_rules::activate(&[(printed, &X_SPELL)]);
    let p = Player::P0;
    for x in [0, 2] {
        let mut base = scenario(p);
        let creature = spawn(&mut base, p, printed, Zone::Hand);
        act(&mut base, Action::AnnounceCast { card: creature });
        act(&mut base, Action::ChooseX { value: x });
        pay(&mut base);
        assert_eq!(base.state.stack.len(), 2);
        for countered in [false, true] {
            let mut g = base.clone();
            if countered {
                let counter = put(&mut g, p.other(), "Essence Scatter", Zone::Hand);
                act(&mut g, Action::Pass);
                cast(&mut g, counter, Some(Target::Spell(creature)));
            }
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].life, 20 + i128::from(x));
            assert_eq!(
                g.object_view(creature).zone,
                if countered {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
        }
    }
}

const SELF_CAST_MODES: &[TriggeredAbility] = &[
    TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Choose no modes",
                    targets: TargetPlan::NONE,
                    program: &[],
                },
                SpellMode {
                    text: "Choose two modes",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::GainLife(
                        PlayerSet::Controller,
                        AmountValue::ChosenX,
                    )],
                },
                SpellMode {
                    text: "Choose three modes",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::draw(1)],
                },
                SpellMode {
                    text: "Pay for a new triggered ability",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::PayColoredUnitsReflexive {
                        ability: 1,
                        color: ChoiceColor::Green,
                        maximum: 3,
                    }],
                },
            ],
            selection: ModeSelection::UpToStat {
                counts: &[0, 2, 3, 1],
                maximum: StatValue::Fixed(2),
            },
        }],
    },
    TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Choose no modes",
                    targets: TargetPlan::NONE,
                    program: &[],
                },
                SpellMode {
                    text: "Choose three modes",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::GainLife(
                        PlayerSet::Controller,
                        AmountValue::ChosenX,
                    )],
                },
            ],
            selection: ModeSelection::UpToX(&[0, 3]),
        }],
    },
];
const MODAL_X: CardRules = CardRules {
    triggers: SELF_CAST_MODES,
    ..X_SPELL
};
const MODAL_NO_X: CardRules = CardRules {
    extras: &CardExtras::EMPTY,
    ..MODAL_X
};

#[test]
fn self_cast_modes_keep_their_stat_limit_and_resolve_with_the_spells_actual_x() {
    let variable = Card::from_name("Shivan Devastator").unwrap();
    let fixed = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(variable, &MODAL_X), (fixed, &MODAL_NO_X)]);
    let p = Player::P1;
    for (card, announced) in [(fixed, None), (variable, Some(1)), (variable, Some(4))] {
        let mut g = scenario(p);
        let source = spawn(&mut g, p, card, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: source });
        if let Some(value) = announced {
            act(&mut g, Action::ChooseX { value });
        }
        pay(&mut g);
        assert!(g.legal_actions().contains(&Action::ChooseMode { mode: 0 }));
        assert_eq!(
            g.state.announcing.as_ref().unwrap().item.modal_choice_limit,
            Some(2)
        );
        reject(&mut g, Action::ChooseMode { mode: 2 });
        act(&mut g, Action::ChooseMode { mode: 1 });
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].life,
            20 + i128::from(announced.unwrap_or(0))
        );
    }
}

#[test]
fn a_reflexive_mode_limit_uses_its_own_payment_after_a_stat_bounded_choice() {
    let card = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(card, &MODAL_NO_X)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, card, Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: source });
    pay(&mut g);
    act(&mut g, Action::ChooseMode { mode: 3 });
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for units in [1, 3] {
        let mut branch = g.clone();
        act(&mut branch, Action::ChooseX { value: units });
        act(
            &mut branch,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, units, 0],
            },
        );
        let child = &branch.state.announcing.as_ref().unwrap().item;
        assert_eq!(child.modal_choice_limit, None);
        assert_eq!(child.x, Some(units));
        if units < 3 {
            reject(&mut branch, Action::ChooseMode { mode: 1 });
            act(&mut branch, Action::ChooseMode { mode: 0 });
        } else {
            act(&mut branch, Action::ChooseMode { mode: 1 });
        }
        settle(&mut branch);
        assert_eq!(
            branch.state.players[p.index()].life,
            if units == 3 { 23 } else { 20 }
        );
    }
}

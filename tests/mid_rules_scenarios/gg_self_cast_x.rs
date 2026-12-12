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
        program: &[Instruction::GainLifeScaled(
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

const SELF_CAST_MODES: &[TriggeredAbility] = &[TriggeredAbility {
    condition: TriggerCondition::SelfCast,
    targets: TargetPlan::NONE,
    program: &[Instruction::ModalUpToStat {
        maximum: StatValue::Fixed(2),
        modes: &[
            SpellMode {
                text: "Choose no modes",
                targets: TargetPlan::NONE,
                program: &[],
            },
            SpellMode {
                text: "Choose two modes",
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLifeScaled(
                    PlayerSet::Controller,
                    AmountValue::ChosenX,
                )],
            },
            SpellMode {
                text: "Choose three modes",
                targets: TargetPlan::NONE,
                program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            },
        ],
        counts: &[0, 2, 3],
    }],
}];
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
        reject(&mut g, Action::ChooseMode { mode: 2 });
        act(&mut g, Action::ChooseMode { mode: 1 });
        assert_eq!(g.state.stack.last().unwrap().modal_choice_limit, Some(2));
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].life,
            20 + i128::from(announced.unwrap_or(0))
        );
    }
}

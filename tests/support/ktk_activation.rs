use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::cards::*;

const SHRINK: Instruction = Instruction::Grow {
    subject: Subject::Targets,
    amount: AmountValue::ChosenX,
    power: -1,
    toughness: -1,
};
pub(super) const EXILE_X: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileXGraveyardCards,
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana_and_tap(ManaCost::ZERO)
        },
        one(TargetRule::CREATURE),
        &[Instruction::ActivationX, SHRINK],
    )],
    ..CardRules::EMPTY
};
pub(super) const COUNTERS_X: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemoveChosenXPermanentCounters {
                    amount: None,
                    kind: CounterKind::PlusOne,
                    bearer_kinds: CREATURE_KIND,
                },
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::BLACK)
        },
        one(TargetRule::CREATURE),
        &[SHRINK],
    )],
    ..CardRules::EMPTY
};

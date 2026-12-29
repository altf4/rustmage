const TAP: ActivationCost = ActivationCost::TAP;

const TAP_ABILITY: ActivatedAbility = ActivatedAbility::untargeted(TAP, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::colorless(1))],
            ..TAP_ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..TAP
            },
            program: &[Instruction::draw(1), Instruction::discard(1)],
            ..TAP_ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                ..TAP
            },
            program: &[Instruction::draw(1)],
            ..TAP_ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 6,
                mana_component: true,
                ..TAP
            },
            targets: one(TargetRule::in_your_graveyard(0)),
            program: &[Instruction::RETURN_TO_HAND],
            ..TAP_ABILITY
        },
    ],
    ..CardRules::EMPTY
};

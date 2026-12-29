const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            guard: ActivationGuard::at_least(
                StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                1,
            ),
            cost: ActivationCost {
                generic: 3,
                mana_component: true,
                ..TAP.cost
            },
            program: &[Instruction::draw(1)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};

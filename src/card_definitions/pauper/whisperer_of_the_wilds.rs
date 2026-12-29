pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            guard: ActivationGuard::at_least(
                StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                1,
            ),
            ..ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Green,
                2,
            ))])
        },
    ],
    ..CardRules::EMPTY
};

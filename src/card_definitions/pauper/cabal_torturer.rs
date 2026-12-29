pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, -1, -1)],
        ),
        ActivatedAbility {
            guard: ActivationGuard::THRESHOLD,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black; 2]))
                },
                one(TargetRule::CREATURE),
                &[Instruction::grow(Subject::Targets, -2, -2)],
            )
        },
    ],
    ..CardRules::EMPTY
};

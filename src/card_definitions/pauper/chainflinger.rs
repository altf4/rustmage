pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            one(TargetRule::Any),
            &[Instruction::damage(1)],
        ),
        ActivatedAbility {
            guard: ActivationGuard::THRESHOLD,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
                },
                one(TargetRule::Any),
                &[Instruction::damage(2)],
            )
        },
    ],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        ),
        ActivatedAbility {
            guard: ActivationGuard::THRESHOLD,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White; 2]))
                },
                TargetPlan::exactly(2, TargetRule::CREATURE),
                &[Instruction::Tap(Subject::Targets)],
            )
        },
    ],
    ..CardRules::EMPTY
};

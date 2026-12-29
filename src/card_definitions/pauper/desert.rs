pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::EndCombat,
            ..ActivatedAbility::battlefield(
                ActivationCost::TAP,
                one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Attacking,
                }),
                &[Instruction::damage(1)],
            )
        },
    ],
    ..CardRules::EMPTY
};

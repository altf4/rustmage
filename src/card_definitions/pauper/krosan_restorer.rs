pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::LAND),
            &[Instruction::Untap(Subject::Targets)],
        ),
        ActivatedAbility {
            guard: ActivationGuard::THRESHOLD,
            ..ActivatedAbility::battlefield(
                ActivationCost::TAP,
                TargetPlan::up_to(3, TargetRule::LAND),
                &[Instruction::Untap(Subject::Targets)],
            )
        },
    ],
    ..CardRules::EMPTY
};

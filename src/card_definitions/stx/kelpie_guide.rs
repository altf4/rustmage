pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::YOURS
            })),
            &[Instruction::Untap(Subject::Targets)],
        ),
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::CONTROLLER_LANDS, 8),
            ..ActivatedAbility::battlefield(
                ActivationCost::TAP,
                one(TargetRule::PERMANENT),
                &[Instruction::Tap(Subject::Targets)],
            )
        },
    ],
    ..CardRules::EMPTY
};

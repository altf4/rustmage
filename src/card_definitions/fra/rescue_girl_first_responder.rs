pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::YOURS
            })),
            &[Instruction::RETURN_TO_HAND],
        )
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};

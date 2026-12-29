pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 3, 3)],
    )],
    ..CardRules::EMPTY
};

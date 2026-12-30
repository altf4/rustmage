pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP.with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -2, -2)],
    )],
    ..CardRules::EMPTY
};

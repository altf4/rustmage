pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -1, 0)],
    )],
    ..CardRules::EMPTY
};

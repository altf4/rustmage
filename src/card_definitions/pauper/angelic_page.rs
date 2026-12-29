pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[Instruction::grow(Subject::Targets, 1, 1)],
    )],
    ..CardRules::EMPTY
};

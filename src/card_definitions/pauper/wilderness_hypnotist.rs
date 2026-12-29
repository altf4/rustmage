pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Colors(colors::RED | colors::GREEN),
        }),
        &[Instruction::grow(Subject::Targets, -2, 0)],
    )],
    ..CardRules::EMPTY
};

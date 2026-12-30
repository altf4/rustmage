pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::OTHER_CREATURE,
            predicate: &TargetPredicate::Subtype("Minotaur"),
        }),
        &[Instruction::grow(Subject::Targets, 1, 1)],
    )],
    ..CardRules::EMPTY
};

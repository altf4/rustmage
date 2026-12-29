pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Subtype("Assembly-Worker"),
        }),
        &[Instruction::grow(Subject::Targets, 1, 1)],
    )],
    ..CardRules::EMPTY
};

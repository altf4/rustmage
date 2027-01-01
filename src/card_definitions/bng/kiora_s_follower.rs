pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::OtherThanSource,
        }),
        &[Instruction::Untap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};

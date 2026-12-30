pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::LAND,
            predicate: &TargetPredicate::Subtype("Forest"),
        }),
        &[Instruction::Untap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};

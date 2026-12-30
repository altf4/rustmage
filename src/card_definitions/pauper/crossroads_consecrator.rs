pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::GREEN),
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            },
            predicate: &TargetPredicate::Subtype("Human"),
        }),
        &[Instruction::grow(Subject::Targets, 1, 1)],
    )],
    ..CardRules::EMPTY
};

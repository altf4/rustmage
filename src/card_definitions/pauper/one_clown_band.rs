pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
        one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Subtype("Robot"),
        }),
        &[Instruction::grow(Subject::Targets, 2, 0)],
    )],
    ..CardRules::EMPTY
};

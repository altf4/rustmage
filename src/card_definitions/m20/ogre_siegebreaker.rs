pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Black, ChoiceColor::Red],
        )),
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Damaged,
        }),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};

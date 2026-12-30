pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Subtype("Spirit"),
        }),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};

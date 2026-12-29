pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::Colors(colors::WHITE | colors::BLACK),
        }),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[Instruction::damage(1)],
    )],
    ..CardRules::EMPTY
};

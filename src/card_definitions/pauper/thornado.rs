pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[Instruction::DESTROY],
    ),
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Green],
    ))],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(LAND_KIND),
            predicate: &TargetPredicate::Basic,
        }),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};

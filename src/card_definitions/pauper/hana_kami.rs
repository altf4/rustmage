pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
        },
        one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::Subtype("Arcane"),
        }),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};

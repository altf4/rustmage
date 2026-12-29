pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]))
        },
        &[Instruction::create_tokens(
            Card::from_catalogue_id(16009),
            1,
        )],
    )],
    ..CardRules::EMPTY
};

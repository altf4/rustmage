pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
        },
        &[Instruction::create_tokens(
            Card::from_catalogue_id(16007),
            1,
        )],
    )],
    ..CardRules::EMPTY
};

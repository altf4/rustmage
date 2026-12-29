pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            .with_self_sacrifice(),
        &[Instruction::create_tokens(
            Card::from_catalogue_id(16007),
            1,
        )],
    )],
    ..CardRules::EMPTY
};

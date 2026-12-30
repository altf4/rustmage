pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
            .with_self_sacrifice(),
        &[Instruction::create_tokens(
            Card::from_catalogue_id(11421),
            1,
        )],
    )],
    ..CardRules::EMPTY
};

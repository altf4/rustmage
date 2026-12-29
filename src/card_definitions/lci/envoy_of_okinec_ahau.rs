pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White])),
        &[Instruction::create_tokens(Card(5267), 1)],
    )],
    ..CardRules::EMPTY
};

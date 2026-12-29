pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5487),
        1,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
        },
        &[Instruction::create_tokens(Card(5487), 1)],
    )],
    ..CardRules::EMPTY
};

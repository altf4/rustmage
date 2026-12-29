pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5241),
        1,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White; 2]))
        },
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Subtype("Equipment"),
            1,
            false,
        ))],
    )],
    ..CardRules::EMPTY
};

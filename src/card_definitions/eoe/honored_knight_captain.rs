pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5241),
        1,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White; 2]))
            .with_self_sacrifice(),
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Subtype("Equipment"),
            1,
            false,
        ))],
    )],
    ..CardRules::EMPTY
};

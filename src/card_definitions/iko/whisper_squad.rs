pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Name("Whisper Squad"),
            1,
            true,
        ))],
    )],
    ..CardRules::EMPTY
};

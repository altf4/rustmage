pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[ActivatedAbility::outlast(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};

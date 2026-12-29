pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};

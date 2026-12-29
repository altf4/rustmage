pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};

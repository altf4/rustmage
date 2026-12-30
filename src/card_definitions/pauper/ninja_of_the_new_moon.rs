pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 3),
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};

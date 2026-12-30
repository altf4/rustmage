pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Black],
    ))],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};

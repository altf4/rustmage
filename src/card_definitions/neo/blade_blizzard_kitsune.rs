pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DOUBLE_STRIKE,
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        3,
        &[ChoiceColor::White],
    ))],
    ..CardRules::EMPTY
};

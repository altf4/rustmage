pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[ActivatedAbility::outlast(ManaCost::with_symbols(
        1,
        &[ChoiceColor::White],
    ))],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::cycling(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
    ],
    ..CardRules::EMPTY
};

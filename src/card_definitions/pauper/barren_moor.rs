pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::cycling(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
    ],
    ..CardRules::EMPTY
};

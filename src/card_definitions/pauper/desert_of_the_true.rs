pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::cycling(ManaCost::with_symbols(1, &[ChoiceColor::White])),
    ],
    ..CardRules::EMPTY
};

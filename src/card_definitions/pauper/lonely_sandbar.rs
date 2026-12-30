pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::cycling(ManaCost::BLUE),
    ],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::ColorExcept(ChoiceColor::White)),
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::TAP_CHOSEN_COLOR,
    ],
    ..CardRules::EMPTY
};

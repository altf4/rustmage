pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessRevealOrControlSubtype("Dragon"),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::TAP_CHOSEN_COLOR],
    ..CardRules::EMPTY
};

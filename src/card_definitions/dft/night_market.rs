// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::TAP_CHOSEN_COLOR,
        ActivatedAbility::cycling(generic(3)),
    ],
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};

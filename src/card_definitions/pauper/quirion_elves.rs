pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::TAP_CHOSEN_COLOR,
    ],
    ..CardRules::EMPTY
};

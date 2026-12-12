pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CardName),
        named_activation_lock: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

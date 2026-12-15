pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Flying", "Hexproof"])),
        entry_mode_counters: &[&[CounterKind::Flying], &[CounterKind::Hexproof]],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

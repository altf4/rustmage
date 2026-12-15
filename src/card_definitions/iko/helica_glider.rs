pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Flying", "First strike"])),
        entry_mode_counters: &[&[CounterKind::Flying], &[CounterKind::FirstStrike]],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

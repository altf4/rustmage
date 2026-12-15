pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Reach", "Vigilance"])),
        entry_mode_counters: &[&[CounterKind::Reach], &[CounterKind::Vigilance]],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

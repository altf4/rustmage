pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Trample", "Menace"])),
        entry_mode_counters: &[&[CounterKind::Trample], &[CounterKind::Menace]],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Deathtouch", "Lifelink"])),
        entry_mode_counters: &[&[CounterKind::Deathtouch], &[CounterKind::Lifelink]],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&[
            "Menace + deathtouch",
            "Menace + lifelink",
            "Deathtouch + lifelink",
        ])),
        entry_mode_counters: &[
            &[CounterKind::Menace, CounterKind::Deathtouch],
            &[CounterKind::Menace, CounterKind::Lifelink],
            &[CounterKind::Deathtouch, CounterKind::Lifelink],
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

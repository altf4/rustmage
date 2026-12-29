const HUMANS: EntryCounterRule = EntryCounterRule {
    guard: StepGuard::Always,
    amount: EntryCounterAmount::Stat(StatValue::Count(CountFilter {
        subtype: Some("Human"),
        other: true,
        cards_only: true,
        ..CountFilter::controlled(0)
    })),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::ward::<2>()],
    extras: &CardExtras {
        entry_counter_rules: &[HUMANS; 2],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

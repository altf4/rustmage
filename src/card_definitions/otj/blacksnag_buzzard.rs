pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::CreatureDied,
            amount: EntryCounterAmount::Fixed(1),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

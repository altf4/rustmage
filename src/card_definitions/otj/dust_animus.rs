const LANDS: CountFilter = CountFilter::controlled(LAND_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::at_least(StatValue::UntappedCount(LANDS), 5),
            amount: EntryCounterAmount::FixedCounters(&[
                (CounterKind::PlusOne, 2),
                (CounterKind::Lifelink, 1),
            ]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

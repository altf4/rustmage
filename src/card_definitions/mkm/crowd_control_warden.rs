const OTHER_CREATURES: StatValue = StatValue::Count(CountFilter {
    other: true,
    ..CountFilter::controlled(CREATURE_KIND)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]),
            alternatives: &[
                ManaCost::with_symbols(3, &[ChoiceColor::White, ChoiceColor::Green]),
                ManaCost::with_symbols(3, &[ChoiceColor::White; 2]),
            ],
            modifier: DisguiseCostModifier::None,
        }),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::Stat(OTHER_CREATURES),
        }],
        as_turned_face_up_counters: &[(
            CounterKind::PlusOne,
            TurnUpCounterAmount::Stat(OTHER_CREATURES),
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

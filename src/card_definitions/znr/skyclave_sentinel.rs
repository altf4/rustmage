pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING.union(Keywords::DEFENDER),
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackWithoutDefenderWhen(
            StepGuard::at_least(StatValue::SourceCounters(CounterKind::PlusOne), 1),
        )],
    }],
    extras: &CardExtras {
        kicker_cost: Some(generic(4)),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

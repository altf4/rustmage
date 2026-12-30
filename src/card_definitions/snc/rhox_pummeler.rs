pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 3),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::TRAMPLE).when(StatValue::AtLeast {
                value: &StatValue::SourceCounters(CounterKind::Shield),
                minimum: 1,
            }),
        )],
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Shield, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

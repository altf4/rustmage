pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::Counters {
                filter: ReplacementFilter::Creature,
                kind: Some(CounterKind::PlusOne),
                effects_only: false,
                factor: 1,
                add: 1,
            },
        )],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::AtLeast {
                value: &StatValue::SourceCounters(CounterKind::PlusOne),
                minimum: 1,
            },
            keywords: Keywords::REACH,
        }],
    }],
    ..CardRules::EMPTY
};

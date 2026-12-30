pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::LIFELINK).when(StatValue::AtLeast {
                value: &StatValue::SourceCounters(CounterKind::PlusOne),
                minimum: 1,
            }),
        )],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::TRAMPLE)
                .when(StatValue::SourceCounters(CounterKind::PlusOne)),
        )],
    }],
    ..CardRules::EMPTY
};

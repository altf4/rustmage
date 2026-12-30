pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::DEATHTOUCH.union(Keywords::LIFELINK)).when(
                StatValue::AtLeast {
                    value: &StatValue::OpponentPoisonCounters,
                    minimum: 3,
                },
            ),
        )],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::AtLeast {
                value: &StatValue::OpponentPoisonCounters,
                minimum: 3,
            },
            keywords: Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
        }],
    }],
    ..CardRules::EMPTY
};

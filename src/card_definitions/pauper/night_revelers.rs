pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(StatValue::AtLeast {
                value: &StatValue::Count(CountFilter {
                    subtype: Some("Human"),
                    ..CountFilter::battlefield(CastRelation::Opponent, 0)
                }),
                minimum: 1,
            }),
        )],
    }],
    ..CardRules::EMPTY
};

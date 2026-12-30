const DYNAMIC: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::Count(CountFilter {
            subtype: Some("Illusion"),
            ..CountFilter::battlefield(CastRelation::Any, 0)
        }),
        multiplier: 1,
        offset: 0,
    }),
    toughness: Some(StatExpr {
        value: StatValue::Count(CountFilter {
            subtype: Some("Illusion"),
            ..CountFilter::battlefield(CastRelation::Any, 0)
        }),
        multiplier: 1,
        offset: 0,
    }),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DYNAMIC)],
    }],
    ..CardRules::EMPTY
};

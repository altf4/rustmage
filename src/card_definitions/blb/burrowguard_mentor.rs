pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(StatExpr {
                value: StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                multiplier: 1,
                offset: 0,
            }),
            toughness: Some(StatExpr {
                value: StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                multiplier: 1,
                offset: 0,
            }),
        })],
    }],
    ..CardRules::EMPTY
};

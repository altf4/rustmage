const FORESTS: StatExpr = StatExpr {
    value: StatValue::Count(CountFilter {
        subtype: Some("Forest"),
        ..CountFilter::controlled(LAND_KIND)
    }),
    multiplier: 1,
    offset: 0,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(FORESTS),
            toughness: Some(FORESTS),
        })],
    }],
    ..CardRules::EMPTY
};

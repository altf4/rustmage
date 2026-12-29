// Oracle and pinned XMage reviewed. This is a characteristic-defining ability.
const STATS: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::DistinctNames(CountFilter::controlled(LAND_KIND)),
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Cda,
    fragments: &[StaticAbilityFragment::DynamicStats(STATS)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::REACH.union(Keywords::VIGILANCE),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};

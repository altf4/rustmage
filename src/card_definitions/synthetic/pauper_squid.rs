pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(
            KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(StatValue::Count(CountFilter {
                subtype: Some("Island"),
                ..CountFilter::battlefield(CastRelation::Opponent, LAND_KIND)
            })),
        )],
    }],
    ..CardRules::EMPTY
};

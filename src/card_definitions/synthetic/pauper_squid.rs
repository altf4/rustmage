pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(
            KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 1,
                kind: 2,
                exclude: 0,
                subtype: Some("Island"),
                other: false,
                basic: false,
                cards_only: false,
            })),
        )],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 1,
                kind: 2,
                exclude: 0,
                subtype: Some("Island"),
                other: false,
                basic: false,
                cards_only: false,
            }),
            keywords: Keywords::CANT_BE_BLOCKED,
        }],
    }],
    ..CardRules::EMPTY
};

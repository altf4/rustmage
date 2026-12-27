pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::AtLeast {
                value: &StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 64,
                    exclude: 0,
                    subtype: Some("Tezzeret"),
                    basic: false,
                    other: false,
                    cards_only: false,
                }),
                minimum: 1,
            },
            keywords: Keywords::MENACE,
        }],
    }],
    ..CardRules::EMPTY
};

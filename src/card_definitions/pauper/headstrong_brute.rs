pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::CANT_BLOCK,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::AtLeast {
                value: &StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Pirate"),
                    basic: false,
                    other: true,
                    cards_only: false,
                }),
                minimum: 1,
            },
            keywords: Keywords::MENACE,
        }],
    }],
    ..CardRules::EMPTY
};

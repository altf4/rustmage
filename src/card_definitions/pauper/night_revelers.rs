pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(StatValue::AtLeast {
                value: &StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 1,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Human"),
                    basic: false,
                    other: false,
                    cards_only: false,
                }),
                minimum: 1,
            }),
        )],
    }],
    ..CardRules::EMPTY
};

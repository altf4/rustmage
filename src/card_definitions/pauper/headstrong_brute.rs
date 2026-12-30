pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::CANT_BLOCK,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::MENACE).when(StatValue::AtLeast {
                value: &StatValue::Count(CountFilter {
                    subtype: Some("Pirate"),
                    other: true,
                    ..CountFilter::controlled(0)
                }),
                minimum: 1,
            }),
        )],
    }],
    ..CardRules::EMPTY
};

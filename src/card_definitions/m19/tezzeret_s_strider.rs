pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::MENACE).when(StatValue::AtLeast {
                value: &StatValue::Count(CountFilter {
                    subtype: Some("Tezzeret"),
                    ..CountFilter::controlled(PLANESWALKER_KIND)
                }),
                minimum: 1,
            }),
        )],
    }],
    ..CardRules::EMPTY
};

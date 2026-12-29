pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::TRAMPLE).when(StatValue::AtLeast {
                value: &StatValue::ControlledSnow(LAND_KIND),
                minimum: 1,
            }),
        )],
    }],
    ..CardRules::EMPTY
};

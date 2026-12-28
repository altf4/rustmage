pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::AtLeast {
                value: &StatValue::ControlledSnow(2),
                minimum: 1,
            },
            keywords: Keywords::TRAMPLE,
        }],
    }],
    ..CardRules::EMPTY
};

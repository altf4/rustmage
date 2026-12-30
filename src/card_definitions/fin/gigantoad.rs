pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::CONTROLLER_LANDS,
                    minimum: 7,
                },
                2,
                2,
            ),
        )],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                    minimum: 4,
                },
                2,
                0,
            ),
        )],
    }],
    ..CardRules::EMPTY
};

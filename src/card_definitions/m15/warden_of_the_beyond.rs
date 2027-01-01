pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::exile(CastRelation::Opponent, 0)),
                    minimum: 1,
                },
                2,
                2,
            ),
        )],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::Count(CountFilter::controlled(ARTIFACT_KIND | ENCHANTMENT_KIND)),
                1,
                1,
            ),
        )],
    }],
    ..CardRules::EMPTY
};

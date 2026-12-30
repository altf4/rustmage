pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::Count(CountFilter {
                    exclude: CREATURE_KIND | LAND_KIND,
                    ..CountFilter::in_your_graveyard(0)
                }),
                1,
                1,
            ),
        )],
    }],
    ..CardRules::EMPTY
};

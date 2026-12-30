const WASTES: StatValue = StatValue::NamedCount {
    filter: CountFilter::controlled(LAND_KIND),
    name: "Wastes",
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(WASTES, 1, 1),
        )],
    }],
    ..CardRules::EMPTY
};

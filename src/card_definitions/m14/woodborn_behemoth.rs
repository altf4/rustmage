const EIGHT_LANDS: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter::controlled(LAND_KIND)),
    minimum: 8,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::TRAMPLE).when(EIGHT_LANDS),
            ),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(EIGHT_LANDS, 4, 4)),
        ],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                    minimum: 4,
                },
                1,
                1,
            )),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::LIFELINK).when(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                    minimum: 4,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};

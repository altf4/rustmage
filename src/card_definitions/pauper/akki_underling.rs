const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::ControllerHandSize,
        minimum: 7,
    },
    2,
    1,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(BONUSES[0]),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::FIRST_STRIKE).when(
                StatValue::AtLeast {
                    value: &StatValue::ControllerHandSize,
                    minimum: 7,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};

const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::GRAVEYARD_CARDS,
        minimum: 7,
    },
    1,
    1,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(BONUSES[0]),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::FLYING).when(
                StatValue::AtLeast {
                    value: &StatValue::GRAVEYARD_CARDS,
                    minimum: 7,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};

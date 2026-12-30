const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
        minimum: 4,
    },
    1,
    0,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(BONUSES[0]),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::VIGILANCE).when(
                StatValue::AtLeast {
                    value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
                    minimum: 4,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};

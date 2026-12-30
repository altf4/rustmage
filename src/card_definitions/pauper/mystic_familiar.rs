const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::GRAVEYARD_CARDS,
        minimum: 7,
    },
    1,
    1,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(BONUSES[0]),
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::PROTECTION_BLACK).when(StatValue::AtLeast {
                    value: &StatValue::GRAVEYARD_CARDS,
                    minimum: 7,
                }),
            ),
        ],
    }],
    ..CardRules::EMPTY
};

// Count the two independently satisfied life thresholds.
const BOTH: StatValue = StatValue::AtLeast {
    value: &StatValue::Sum(&[
        StatValue::AtLeast {
            value: &StatValue::ControllerLife,
            minimum: 30,
        },
        StatValue::OpponentLifeAtMost(10),
    ]),
    minimum: 2,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::LIFELINK
        .union(Keywords::PROTECTION_WHITE)
        .union(Keywords::PROTECTION_BLACK),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::FLYING).when(BOTH)),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(BOTH, 6, 6)),
        ],
    }],
    ..CardRules::EMPTY
};

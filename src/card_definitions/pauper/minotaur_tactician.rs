const BONUSES: &[ScalingModifier] = &[
    ScalingModifier::source(
        StatValue::HasColor {
            filter: CountFilter::controlled(CREATURE_KIND),
            color: ChoiceColor::White,
        },
        1,
        1,
    ),
    ScalingModifier::source(
        StatValue::HasColor {
            filter: CountFilter::controlled(CREATURE_KIND),
            color: ChoiceColor::Blue,
        },
        1,
        1,
    ),
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[1])],
        },
    ],
    ..CardRules::EMPTY
};

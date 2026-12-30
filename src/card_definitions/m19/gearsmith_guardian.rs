const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::HasColor {
        filter: CountFilter::controlled(CREATURE_KIND),
        color: ChoiceColor::Blue,
    },
    2,
    0,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    ..CardRules::EMPTY
};

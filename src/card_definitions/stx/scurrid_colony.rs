const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::CONTROLLER_LANDS,
        minimum: 8,
    },
    2,
    2,
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::REACH,
    static_groups: GROUPS,
    ..CardRules::EMPTY
};

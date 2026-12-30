const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::CounterBearingCreatures,
        minimum: 1,
    },
    1,
    2,
);
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesWithLessPower],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};

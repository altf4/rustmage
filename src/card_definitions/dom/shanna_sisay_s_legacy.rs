// Direct typed behavior from the paired Oracle and pinned XMage sources.
const SCALING: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
    1,
    1,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CannotBeTargetedByOpposingAbilities],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(SCALING)],
        },
    ],
    ..CardRules::EMPTY
};

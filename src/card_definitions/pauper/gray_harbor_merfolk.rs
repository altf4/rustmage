const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::ControlsCommanderOfKinds(CREATURE_KIND | PLANESWALKER_KIND),
    2,
    0,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::CANT_BE_BLOCKED,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
    }],
    ..CardRules::EMPTY
};

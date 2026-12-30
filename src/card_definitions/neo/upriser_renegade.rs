const BOOST: ScalingModifier =
    ScalingModifier::source(StatValue::OtherControlledModifiedCreatures, 2, 0);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BOOST)],
    }],
    ..CardRules::EMPTY
};

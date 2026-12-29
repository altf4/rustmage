const TOUGHNESS: ScalingModifier =
    ScalingModifier::source(StatValue::Not(&StatValue::ControllerTurn), 0, 2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(TOUGHNESS)],
    }],
    ..CardRules::EMPTY
};

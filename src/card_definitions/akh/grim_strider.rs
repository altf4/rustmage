// Direct typed behavior from pinned Oracle and XMage sources.
const HAND_PENALTY: ScalingModifier =
    ScalingModifier::source(StatValue::ControllerHandSize, -1, -1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),

    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(HAND_PENALTY)],
    }],
    ..CardRules::EMPTY
};

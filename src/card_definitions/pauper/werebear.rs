const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::GRAVEYARD_CARDS,
        minimum: 7,
    },
    3,
    3,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    activated: &[ActivatedAbility::TAP_GREEN],
    ..CardRules::EMPTY
};

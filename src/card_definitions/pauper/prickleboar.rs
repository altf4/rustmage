const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(StatValue::ControllerTurn, 2, 0)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(BONUSES[0]),
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::FIRST_STRIKE).during_your_turn(),
            ),
        ],
    }],
    ..CardRules::EMPTY
};

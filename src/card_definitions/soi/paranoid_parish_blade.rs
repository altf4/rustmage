const DELIRIUM: StatValue = StatValue::AtLeast {
    value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
    minimum: 4,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(DELIRIUM, 1, 0)),
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::FIRST_STRIKE).when(DELIRIUM),
            ),
        ],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::DOUBLE_STRIKE).when(StatValue::AtLeast {
                value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
                minimum: 4,
            }),
        )],
    }],
    ..CardRules::EMPTY
};

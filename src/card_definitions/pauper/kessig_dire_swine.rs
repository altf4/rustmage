pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::AtLeast {
                value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
                minimum: 4,
            },
            keywords: Keywords::TRAMPLE,
        }],
    }],
    ..CardRules::EMPTY
};

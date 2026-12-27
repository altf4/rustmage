pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DOUBLE_STRIKE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureKeywordGrant {
            keyword: Keywords::FIRST_STRIKE,
            grant: Keywords::DOUBLE_STRIKE,
        }],
    }],
    ..CardRules::EMPTY
};

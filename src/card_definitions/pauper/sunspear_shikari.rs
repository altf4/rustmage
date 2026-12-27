pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::AtLeast {
                value: &StatValue::SourceEquipmentCount,
                minimum: 1,
            },
            keywords: Keywords::FIRST_STRIKE.union(Keywords::LIFELINK),
        }],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::AtLeast {
                value: &StatValue::CardsDrawnThisTurn,
                minimum: 2,
            },
            keywords: Keywords::LIFELINK.union(Keywords::DEATHTOUCH),
        }],
    }],
    ..CardRules::EMPTY
};

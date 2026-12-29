pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::LIFELINK.union(Keywords::MENACE)).when(
                StatValue::AtLeast {
                    value: &StatValue::CardsDrawnThisTurn,
                    minimum: 2,
                },
            ),
        )],
    }],
    ..CardRules::EMPTY
};

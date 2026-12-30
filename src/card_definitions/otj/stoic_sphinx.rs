pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    keywords: Keywords::FLYING.union(Keywords::FLASH),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HEXPROOF)
                .when(StatValue::Not(&StatValue::SpellsCastThisTurn)),
        )],
    }],
    ..CardRules::EMPTY
};

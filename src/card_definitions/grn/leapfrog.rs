pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::InstantSorcerySpellsCastThisTurn,
            keywords: Keywords::FLYING,
        }],
    }],
    ..CardRules::EMPTY
};

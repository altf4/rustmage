pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant {
            condition: None,
            requires_life_gain: false,
            filter: CreatureFilter::YOURS,
            source_only: false,
            own_turn: false,
            keywords: Keywords::MENACE,
        })],
    }],
    ..CardRules::EMPTY
};

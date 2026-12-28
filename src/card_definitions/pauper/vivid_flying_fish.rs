pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant {
            condition: Some(StatValue::SourceAttacking),
            requires_life_gain: false,
            filter: CreatureFilter::YOURS,
            source_only: true,
            own_turn: false,
            keywords: Keywords::FLYING,
        })],
    }],
    ..CardRules::EMPTY
};

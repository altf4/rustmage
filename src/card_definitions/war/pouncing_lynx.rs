const FIRST_STRIKE: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CreatureFilter::YOURS,
    source_only: true,
    own_turn: true,
    keywords: Keywords::FIRST_STRIKE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(FIRST_STRIKE)],
    }],
    ..CardRules::EMPTY
};

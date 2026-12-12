pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(10, 10),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::TRAMPLE)
        .union(Keywords::LIFELINK)
        .union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::IntrinsicKeywords(
            Keywords::FLYING
                .union(Keywords::VIGILANCE)
                .union(Keywords::TRAMPLE)
                .union(Keywords::LIFELINK)
                .union(Keywords::HASTE),
        )],
    }],
    ..CardRules::EMPTY
};

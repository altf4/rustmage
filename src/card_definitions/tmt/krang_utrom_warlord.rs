pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 9),
    keywords: Keywords::FLYING
        .union(Keywords::HASTE)
        .union(Keywords::TRAMPLE)
        .union(Keywords::INDESTRUCTIBLE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                required_kinds: ARTIFACT_KIND,
                ..CreatureFilter::OTHER_YOURS
            },
            Keywords::FLYING
                .union(Keywords::HASTE)
                .union(Keywords::TRAMPLE)
                .union(Keywords::INDESTRUCTIBLE),
        ))],
    }],
    ..CardRules::EMPTY
};

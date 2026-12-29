pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING
        .union(Keywords::LIFELINK)
        .union(Keywords::FIRST_STRIKE),
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Angel")],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::OTHER_YOURS.with_subtype("Angel"),
                Keywords::LIFELINK,
            )),
        ],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::FIRST_STRIKE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OPPONENTS],
            stats: Stats {
                power: -1,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};

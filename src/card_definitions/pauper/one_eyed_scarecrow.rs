pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEFENDER,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                keyword: Keywords::FLYING,
                ..CreatureFilter::OPPONENTS
            }],
            stats: Stats {
                power: -1,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                keyword: Keywords::FLYING,
                ..CreatureFilter::OTHER_YOURS
            }],
            stats: Stats {
                power: 0,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};

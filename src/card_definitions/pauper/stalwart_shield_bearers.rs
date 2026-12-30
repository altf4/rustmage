pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                keyword: Keywords::DEFENDER,
                ..CreatureFilter::OTHER_YOURS
            }],
            stats: Stats {
                power: 0,
                toughness: 2,
            },
        }],
    }],
    ..CardRules::EMPTY
};

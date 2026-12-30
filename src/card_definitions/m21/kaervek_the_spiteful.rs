pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                other: true,
                ..CreatureFilter::ANY
            }],
            stats: Stats {
                power: -1,
                toughness: -1,
            },
        }],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                subtype: Some("Sliver"),
                ..CreatureFilter::YOURS
            }],
            stats: Stats {
                power: 2,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};

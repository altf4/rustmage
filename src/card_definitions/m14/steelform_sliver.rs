pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS.with_subtype("Sliver")],
            stats: Stats {
                power: 0,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS.with_subtype("Sliver")],
            stats: Stats {
                power: 2,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};

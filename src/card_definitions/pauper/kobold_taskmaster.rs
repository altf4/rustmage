pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                subtype: Some("Kobold"),
                ..CreatureFilter::OTHER_YOURS
            }],
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};

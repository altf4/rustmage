// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                subtype: Some("Pirate"),
                attacking: true,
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

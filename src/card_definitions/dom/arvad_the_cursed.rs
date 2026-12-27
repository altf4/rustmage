// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::OtherControlledLegendaryCreatureBonus(Stats {
                power: 2,
                toughness: 2,
            }),
        ],
    }],
    ..CardRules::EMPTY
};

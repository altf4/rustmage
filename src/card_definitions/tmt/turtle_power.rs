pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS.with_subtype("Turtle")],
            stats: Stats {
                power: 2,
                toughness: 2,
            },
        }],
    }],
    ..CardRules::EMPTY
};

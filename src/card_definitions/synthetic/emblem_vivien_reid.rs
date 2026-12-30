pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::YOURS],
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
            },
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS,
                Keywords::VIGILANCE
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::INDESTRUCTIBLE),
            )),
        ],
    }],
    ..CardRules::EMPTY
};

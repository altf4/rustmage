const TRAMPLE: KeywordGrant = KeywordGrant::matching(CreatureFilter::YOURS, Keywords::TRAMPLE);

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
                    power: 3,
                    toughness: 3,
                },
            },
            StaticAbilityFragment::KeywordGrant(TRAMPLE),
        ],
    }],
    ..CardRules::EMPTY
};

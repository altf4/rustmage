pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledPermanentKeywords {
                kinds: 1,
                other: false,
                keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
            },
            StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                }],
                value: StatValue::DistinctDungeonsCompleted,
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledSubtypeUnionKeywords {
                subtypes: &["Wolf", "Werewolf"],
                creature_only: true,
                other: false,
                legendary: false,
                keywords: Keywords::TRAMPLE,
            },
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[
                    CreatureFilter::YOURS.with_subtype("Wolf"),
                    CreatureFilter::YOURS.with_subtype("Werewolf"),
                ],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};

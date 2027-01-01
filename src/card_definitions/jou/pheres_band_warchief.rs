const ABILITIES: Keywords = Keywords::VIGILANCE.union(Keywords::TRAMPLE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: ABILITIES,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledSubtypeUnionKeywords {
                subtypes: &["Centaur"],
                creature_only: true,
                other: true,
                legendary: false,
                keywords: ABILITIES,
            },
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Centaur")],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};

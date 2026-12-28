pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SelfAlternativeManaAndTapPermanents {
                mana: ManaCost {
                    colored: [1, 0, 0, 0, 0, 0],
                    generic: 0,
                },
                count: 4,
                filter: SacrificeFilter {
                    keywords: Keywords::FLYING,
                    ..SacrificeFilter::CREATURE
                },
            }],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::OtherControlledCreatureKeywordGrant {
                keyword: Keywords::FLYING,
                grant: Keywords::INDESTRUCTIBLE,
            }],
        },
    ],
    ..CardRules::EMPTY
};

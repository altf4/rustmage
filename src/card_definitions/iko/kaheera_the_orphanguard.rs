const TRIBES: &[&str] = &["Cat", "Elemental", "Nightmare", "Dinosaur", "Beast"];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledSubtypeUnionKeywords {
                subtypes: TRIBES,
                creature_only: true,
                other: true,
                legendary: false,
                keywords: Keywords::VIGILANCE,
            },
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[
                    CreatureFilter::OTHER_YOURS.with_subtype(TRIBES[0]),
                    CreatureFilter::OTHER_YOURS.with_subtype(TRIBES[1]),
                    CreatureFilter::OTHER_YOURS.with_subtype(TRIBES[2]),
                    CreatureFilter::OTHER_YOURS.with_subtype(TRIBES[3]),
                    CreatureFilter::OTHER_YOURS.with_subtype(TRIBES[4]),
                ],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    extras: &CardExtras {
        companion: Some(CompanionCondition::CreatureSubtypes(TRIBES)),
        cost_alternatives: &[
            ManaCost {
                colored: [1, 0, 0, 0, 1, 0],
                generic: 1,
            },
            ManaCost {
                colored: [0, 0, 0, 0, 2, 0],
                generic: 1,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

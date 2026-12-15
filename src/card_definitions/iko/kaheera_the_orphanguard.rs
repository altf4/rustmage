const TRIBES: &[&str] = &["Cat", "Elemental", "Nightmare", "Dinosaur", "Beast"];

const fn other(subtype: &'static str) -> CreatureFilter {
    CreatureFilter {
        relation: 0,
        other: true,
        subtype: Some(subtype),
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    }
}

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
                    other(TRIBES[0]),
                    other(TRIBES[1]),
                    other(TRIBES[2]),
                    other(TRIBES[3]),
                    other(TRIBES[4]),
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

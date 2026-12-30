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
            ManaCost::with_symbols(1, &[ChoiceColor::White, ChoiceColor::Green]),
            ManaCost::with_symbols(1, &[ChoiceColor::Green; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

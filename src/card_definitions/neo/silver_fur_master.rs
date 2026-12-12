pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::NONE,
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 0,
        colored: [0, 1, 1, 0, 0, 0],
    })],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::NinjutsuActivationReduction(1)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[
                    CreatureFilter {
                        relation: 0,
                        other: true,
                        subtype: Some("Ninja"),
                        keyword: Keywords::NONE,
                        attacking: false,
                        tokens: None,
                        artifact: false,
                    },
                    CreatureFilter {
                        relation: 0,
                        other: true,
                        subtype: Some("Rogue"),
                        keyword: Keywords::NONE,
                        attacking: false,
                        tokens: None,
                        artifact: false,
                    },
                ],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            }],
        },
    ],
    ..CardRules::EMPTY
};

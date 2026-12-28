// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        scaling_modifiers: &[
            ScalingModifier {
                subject: Subject::Source,
                value: StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 2,
                        exclude: 0,
                        subtype: Some("Desert"),
                        basic: false,
                        other: false,
                        cards_only: false,
                    }),
                    minimum: 1,
                },
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
            ScalingModifier {
                subject: Subject::Source,
                value: StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter {
                        zone: CountZone::Graveyard,
                        relation: 0,
                        kind: 2,
                        exclude: 0,
                        subtype: Some("Desert"),
                        basic: false,
                        other: false,
                        cards_only: true,
                    }),
                    minimum: 1,
                },
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
        ..CardExtras::EMPTY
    },
    keywords: Keywords::REACH.union(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                0,
                ScalingModifier {
                    subject: Subject::Source,
                    value: StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter {
                            zone: CountZone::Battlefield,
                            relation: 0,
                            kind: 2,
                            exclude: 0,
                            subtype: Some("Desert"),
                            basic: false,
                            other: false,
                            cards_only: false,
                        }),
                        minimum: 1,
                    },
                    stats: Stats {
                        power: 1,
                        toughness: 1,
                    },
                },
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                1,
                ScalingModifier {
                    subject: Subject::Source,
                    value: StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter {
                            zone: CountZone::Graveyard,
                            relation: 0,
                            kind: 2,
                            exclude: 0,
                            subtype: Some("Desert"),
                            basic: false,
                            other: false,
                            cards_only: true,
                        }),
                        minimum: 1,
                    },
                    stats: Stats {
                        power: 1,
                        toughness: 1,
                    },
                },
            )],
        },
    ],
    ..CardRules::EMPTY
};

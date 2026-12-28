const BONUSES: &[ScalingModifier] = &[
    ScalingModifier {
        subject: Subject::Source,
        value: StatValue::AtLeast {
            value: &StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Mountain"),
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
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Plains"),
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
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(0, BONUSES[0])],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(1, BONUSES[1])],
        },
    ],
    extras: &CardExtras {
        scaling_modifiers: BONUSES,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

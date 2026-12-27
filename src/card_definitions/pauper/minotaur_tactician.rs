const BONUSES: &[ScalingModifier] = &[
    ScalingModifier {
        subject: Subject::Source,
        value: StatValue::HasColor {
            filter: CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 1,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            },
            color: ChoiceColor::White,
        },
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    },
    ScalingModifier {
        subject: Subject::Source,
        value: StatValue::HasColor {
            filter: CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 1,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            },
            color: ChoiceColor::Blue,
        },
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(0, BONUSES[0])],
        },
        StaticAbilityGroup {
            line: 2,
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

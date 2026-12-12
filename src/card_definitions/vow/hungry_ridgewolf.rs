const QUALIFIES: StatValue = StatValue::AtLeast {
    value: &StatValue::CountUnion(&[
        CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 0,
            exclude: 0,
            subtype: Some("Wolf"),
            basic: false,
            other: true,
            cards_only: false,
        },
        CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 0,
            exclude: 0,
            subtype: Some("Werewolf"),
            basic: false,
            other: true,
            cards_only: false,
        },
    ]),
    minimum: 1,
};
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: QUALIFIES,
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: QUALIFIES,
                keywords: Keywords::TRAMPLE,
            },
            StaticAbilityFragment::ScalingModifier(0, BONUS),
        ],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

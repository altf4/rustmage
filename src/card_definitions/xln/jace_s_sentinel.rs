const JACE: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 64,
        exclude: 0,
        subtype: Some("Jace"),
        basic: false,
        other: false,
        cards_only: false,
    }),
    minimum: 1,
};
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: JACE,
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
                condition: JACE,
                keywords: Keywords::CANT_BE_BLOCKED,
            }],
        },
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(0, BONUS)],
        },
    ],
    extras: &CardExtras {
        scaling_modifiers: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

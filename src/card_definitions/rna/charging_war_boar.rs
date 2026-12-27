const DOMRI: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 64,
        exclude: 0,
        subtype: Some("Domri"),
        basic: false,
        other: false,
        cards_only: false,
    }),
    minimum: 1,
};
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: DOMRI,
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::HASTE,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
                condition: DOMRI,
                keywords: Keywords::TRAMPLE,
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

const DOVIN: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 64,
        exclude: 0,
        subtype: Some("Dovin"),
        basic: false,
        other: false,
        cards_only: false,
    }),
    minimum: 1,
};
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: DOVIN,
    stats: Stats {
        power: 2,
        toughness: 2,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: DOVIN,
                keywords: Keywords::VIGILANCE,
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

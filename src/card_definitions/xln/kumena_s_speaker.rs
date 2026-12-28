// Direct typed rules from the pinned Oracle and XMage sources.
const DO_YOU_CONTROL: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
};
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::Sum(&[
            StatValue::Count(CountFilter {
                subtype: Some("Merfolk"),
                other: true,
                ..DO_YOU_CONTROL
            }),
            StatValue::Count(CountFilter {
                kind: 2,
                subtype: Some("Island"),
                ..DO_YOU_CONTROL
            }),
        ]),
        minimum: 1,
    },
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, BONUS)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

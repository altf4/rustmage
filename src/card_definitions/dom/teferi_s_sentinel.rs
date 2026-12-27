const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::CountAllKinds(CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 64,
            exclude: 0,
            subtype: Some("Teferi"),
            basic: false,
            other: false,
            cards_only: false,
        }),
        minimum: 1,
    },
    stats: Stats {
        power: 4,
        toughness: 0,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 6),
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

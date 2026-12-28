const GROWTH: &[ScalingModifier] = &[ScalingModifier {
    subject: Subject::Source,
    value: StatValue::NamedCount {
        filter: CountFilter {
            zone: CountZone::Graveyard,
            relation: -1,
            kind: 0,
            exclude: 0,
            subtype: None,
            basic: false,
            other: false,
            cards_only: true,
        },
        name: "Sound the Call",
    },
    stats: Stats {
        power: 1,
        toughness: 1,
    },
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, GROWTH[0])],
    }],
    extras: &CardExtras {
        scaling_modifiers: GROWTH,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

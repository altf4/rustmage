const BONUSES: &[ScalingModifier] = &[ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::Count(CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 2,
            exclude: 0,
            subtype: None,
            basic: false,
            other: false,
            cards_only: false,
        }),
        minimum: 10,
    },
    stats: Stats {
        power: 10,
        toughness: 10,
    },
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, BONUSES[0])],
    }],
    extras: &CardExtras {
        scaling_modifiers: BONUSES,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

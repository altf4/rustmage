pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            2,
            ScalingModifier {
                subject: Subject::Source,
                value: StatValue::AtLeast {
                    value: &StatValue::CountAllKinds(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 64,
                        exclude: 0,
                        subtype: Some("Yanling"),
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
        )],
    }],
    ..CardRules::EMPTY
};

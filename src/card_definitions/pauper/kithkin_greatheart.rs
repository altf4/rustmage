const BONUSES: &[ScalingModifier] = &[ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::Count(CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 0,
            exclude: 0,
            subtype: Some("Giant"),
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
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(BONUSES[0]),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::FIRST_STRIKE).when(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: Some("Giant"),
                        basic: false,
                        other: false,
                        cards_only: false,
                    }),
                    minimum: 1,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};

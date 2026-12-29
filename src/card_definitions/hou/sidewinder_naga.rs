// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::TRAMPLE).when(StatValue::CountUnion(&[
                    CountFilter {
                        subtype: Some("Desert"),
                        ..CountFilter::controlled(LAND_KIND)
                    },
                    CountFilter {
                        subtype: Some("Desert"),
                        ..CountFilter::in_your_graveyard(LAND_KIND)
                    },
                ])),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                ScalingModifier::source(
                    StatValue::AtLeast {
                        value: &StatValue::CountUnion(&[
                            CountFilter {
                                subtype: Some("Desert"),
                                ..CountFilter::controlled(LAND_KIND)
                            },
                            CountFilter {
                                subtype: Some("Desert"),
                                ..CountFilter::in_your_graveyard(LAND_KIND)
                            },
                        ]),
                        minimum: 1,
                    },
                    1,
                    0,
                ),
            )],
        },
    ],
    ..CardRules::EMPTY
};

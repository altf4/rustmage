// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH.union(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                ScalingModifier::source(
                    StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter {
                            subtype: Some("Desert"),
                            ..CountFilter::controlled(LAND_KIND)
                        }),
                        minimum: 1,
                    },
                    1,
                    1,
                ),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                ScalingModifier::source(
                    StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter {
                            subtype: Some("Desert"),
                            ..CountFilter::in_your_graveyard(LAND_KIND)
                        }),
                        minimum: 1,
                    },
                    1,
                    1,
                ),
            )],
        },
    ],
    ..CardRules::EMPTY
};

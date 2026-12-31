pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttacksEachCombat],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                ScalingModifier::source(
                    StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter {
                            other: true,
                            ..CountFilter::controlled(ARTIFACT_KIND)
                        }),
                        minimum: 1,
                    },
                    2,
                    0,
                ),
            )],
        },
    ],
    ..CardRules::EMPTY
};

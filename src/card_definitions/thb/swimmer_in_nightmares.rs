const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::LargestGraveyard,
        minimum: 10,
    },
    3,
    0,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::StaticRuleGrant(
                KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter {
                        subtype: Some("Ashiok"),
                        ..CountFilter::controlled(PLANESWALKER_KIND)
                    }),
                    minimum: 1,
                }),
            )],
        },
    ],
    ..CardRules::EMPTY
};

const GATES: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Gate"),
    ..CountFilter::controlled(0)
});
const BONUS: ScalingModifier = ScalingModifier::source(GATES, 1, 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::VIGILANCE.union(Keywords::TRAMPLE)).when(
                    StatValue::AtLeast {
                        value: &GATES,
                        minimum: 2,
                    },
                ),
            )],
        },
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
        },
    ],
    ..CardRules::EMPTY
};

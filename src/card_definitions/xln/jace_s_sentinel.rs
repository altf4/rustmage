const JACE: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter {
        subtype: Some("Jace"),
        ..CountFilter::controlled(PLANESWALKER_KIND)
    }),
    minimum: 1,
};
const BONUS: ScalingModifier = ScalingModifier::source(JACE, 1, 0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::StaticRuleGrant(
                KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(JACE),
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

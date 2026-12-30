const DOVIN: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter {
        subtype: Some("Dovin"),
        ..CountFilter::controlled(PLANESWALKER_KIND)
    }),
    minimum: 1,
};
const BONUS: ScalingModifier = ScalingModifier::source(DOVIN, 2, 2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::VIGILANCE).when(DOVIN),
            ),
            StaticAbilityFragment::ScalingModifier(BONUS),
        ],
    }],
    ..CardRules::EMPTY
};

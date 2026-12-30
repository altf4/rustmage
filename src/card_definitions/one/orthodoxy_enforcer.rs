const ARTIFACTS: StatValue = StatValue::Count(CountFilter::controlled(ARTIFACT_KIND));
const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &ARTIFACTS,
        minimum: 2,
    },
    2,
    0,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    ..CardRules::EMPTY
};

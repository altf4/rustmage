const DISTINCT: StatValue = StatValue::DistinctManaValues(CountFilter::in_your_graveyard(0));

const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &DISTINCT,
    minimum: 5,
};
const BOOST: ScalingModifier = ScalingModifier::source(THRESHOLD, 2, 2);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BOOST)],
    }],
    ..CardRules::EMPTY
};

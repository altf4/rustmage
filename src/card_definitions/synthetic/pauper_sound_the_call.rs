const GROWTH: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::NamedCount {
        filter: CountFilter::graveyard(CastRelation::Any, 0),
        name: "Sound the Call",
    },
    1,
    1,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(GROWTH[0])],
    }],
    ..CardRules::EMPTY
};

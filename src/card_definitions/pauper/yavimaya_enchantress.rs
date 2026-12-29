const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::Count(CountFilter::battlefield(
        CastRelation::Any,
        ENCHANTMENT_KIND,
    )),
    1,
    1,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
    }],
    ..CardRules::EMPTY
};

const BOOST: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter::in_your_graveyard(
        ARTIFACT_KIND | ENCHANTMENT_KIND,
    )),
    1,
    0,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BOOST)],
    }],
    ..CardRules::EMPTY
};

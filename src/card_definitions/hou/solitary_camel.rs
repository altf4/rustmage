const DESERT: StatValue = StatValue::Sum(&[
    StatValue::Count(CountFilter {
        subtype: Some("Desert"),
        ..CountFilter::controlled(0)
    }),
    StatValue::Count(CountFilter {
        subtype: Some("Desert"),
        ..CountFilter::in_your_graveyard(0)
    }),
]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::LIFELINK).when(DESERT),
        )],
    }],
    ..CardRules::EMPTY
};

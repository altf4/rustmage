pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::reveal_to_hand(
            SearchFilter::AnyOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Desert")]),
            1,
        ),
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::Count(CountFilter {
                    subtype: Some("Desert"),
                    ..CountFilter::controlled(0)
                }),
                1,
                1,
            ),
        )],
    }],
    ..CardRules::EMPTY
};

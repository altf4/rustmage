pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::DEFENDER,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackWithoutDefenderWhen(
            StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Gate"),
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
        )],
    }],
    ..CardRules::EMPTY
};

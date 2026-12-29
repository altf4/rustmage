pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(
            CombatRestriction {
                subject: Subject::Source,
                attack: true,
                block: false,
                unless: Some(StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        other: true,
                        ..CountFilter::controlled(16)
                    }),
                    minimum: Some(1),
                    maximum: None,
                }),
            },
        )],
    }],
    ..CardRules::EMPTY
};

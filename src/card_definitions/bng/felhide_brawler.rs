pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(
            CombatRestriction {
                subject: Subject::Source,
                attack: false,
                block: true,
                unless: Some(StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Minotaur"),
                        other: true,
                        ..CountFilter::controlled(0)
                    }),
                    1,
                )),
            },
        )],
    }],
    ..CardRules::EMPTY
};

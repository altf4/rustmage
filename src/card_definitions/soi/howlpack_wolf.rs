const SUPPORT: StatValue = StatValue::Sum(&[
    StatValue::Count(CountFilter {
        subtype: Some("Wolf"),
        other: true,
        ..CountFilter::controlled(0)
    }),
    StatValue::Count(CountFilter {
        subtype: Some("Werewolf"),
        other: true,
        ..CountFilter::controlled(0)
    }),
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(
            CombatRestriction {
                subject: Subject::Source,
                attack: false,
                block: true,
                unless: Some(StepGuard::at_least(SUPPORT, 1)),
            },
        )],
    }],
    ..CardRules::EMPTY
};

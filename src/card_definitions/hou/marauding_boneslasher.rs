const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: false,
    block: true,
    unless: Some(StepGuard::Expression {
        value: StatValue::Count(CountFilter {
            subtype: Some("Zombie"),
            other: true,
            ..CountFilter::controlled(0)
        }),
        minimum: Some(1),
        maximum: None,
    }),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(RESTRICTION)],
    }],
    ..CardRules::EMPTY
};

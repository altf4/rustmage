const LIMIT: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: true,
    block: true,
    unless: Some(StepGuard::Expression {
        value: StatValue::Count(CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 0,
            exclude: 0,
            subtype: Some("Giant"),
            basic: false,
            other: true,
            cards_only: false,
        }),
        minimum: Some(1),
        maximum: None,
    }),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(0, LIMIT)],
    }],
    extras: &CardExtras {
        combat_restriction: Some(LIMIT),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

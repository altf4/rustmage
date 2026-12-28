pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(
            0,
            CombatRestriction {
                subject: Subject::Source,
                attack: false,
                block: true,
                unless: Some(StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: Some("Zombie"),
                        basic: false,
                        other: true,
                        cards_only: false,
                    }),
                    minimum: Some(1),
                    maximum: None,
                }),
            },
        )],
    }],
    ..CardRules::EMPTY
};

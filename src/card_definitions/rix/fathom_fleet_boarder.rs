pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: Some("Pirate"),
                        basic: false,
                        other: true,
                        cards_only: false,
                    }),
                    minimum: None,
                    maximum: Some(0),
                },
                skip: 1,
            },
            Instruction::LoseLife(PlayerSet::Controller, 2),
        ],
    }],
    ..CardRules::EMPTY
};

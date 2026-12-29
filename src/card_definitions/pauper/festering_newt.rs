pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::NamedCount {
                        filter: CountFilter {
                            zone: CountZone::Battlefield,
                            relation: 0,
                            kind: 1,
                            exclude: 0,
                            subtype: None,
                            other: false,
                            basic: false,
                            cards_only: false,
                        },
                        name: "Bogbrew Witch",
                    },
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::grow(Subject::Targets, -4, -4),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -1, -1),
        ],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 1,
                        exclude: 0,
                        subtype: None,
                        other: false,
                        basic: false,
                        cards_only: false,
                    }),
                    minimum: Some(4),
                    maximum: None,
                },
                skip: 3,
            },
            Instruction::grow(Subject::Source, 2, 2),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::Skip(1),
            Instruction::grow(Subject::Source, 1, 1),
        ],
    }],
    ..CardRules::EMPTY
};

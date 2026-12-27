pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::GrowScaled {
                subject: Subject::Source,
                amount: AmountValue::Stat(StatValue::AllAttackingSubtype("Kithkin")),
                power: 1,
                toughness: 1,
            },
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::SourceAttacking,
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::IfSubjectSubtype {
                subject: Subject::Source,
                subtype: "Kithkin",
                skip: 1,
            },
            Instruction::Grow {
                subject: Subject::Source,
                power: -1,
                toughness: -1,
            },
        ],
    }],
    ..CardRules::EMPTY
};

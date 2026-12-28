pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::Search(SearchSpec {
                    filter: SearchFilter::Subtype("Aurochs"),
                    maximum: 1,
                    destination: SearchDestination::Hand,
                    tapped: false,
                    reveal: true,
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GrowScaled {
                    subject: Subject::Source,
                    amount: AmountValue::Stat(StatValue::AllAttackingSubtype("Aurochs")),
                    power: 1,
                    toughness: 0,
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
                    subtype: "Aurochs",
                    skip: 1,
                },
                Instruction::Grow {
                    subject: Subject::Source,
                    power: -1,
                    toughness: 0,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};

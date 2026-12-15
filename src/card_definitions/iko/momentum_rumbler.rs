pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfAttacks,
                guard: StepGuard::SourceKeyword {
                    keyword: Keywords::FIRST_STRIKE,
                    present: false,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::FirstStrike,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfAttacks,
                guard: StepGuard::SourceKeyword {
                    keyword: Keywords::FIRST_STRIKE,
                    present: true,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::DOUBLE_STRIKE,
            }],
        },
    ],
    ..CardRules::EMPTY
};

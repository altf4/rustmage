pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfAttacks,
                guard: StepGuard::SourceKeyword {
                    keyword: Keywords::FIRST_STRIKE,
                    present: false,
                },
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::FirstStrike,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfAttacks,
                guard: StepGuard::SourceKeyword {
                    keyword: Keywords::FIRST_STRIKE,
                    present: true,
                },
            },
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::DOUBLE_STRIKE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};

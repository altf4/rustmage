pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                event: &TriggerCondition::SelfBlocksOrBecomesBlockedByCreatureWithKeyword(
                    Keywords::FLYING,
                ),
                guard: StepGuard::at_most(StatValue::SourceAttacking, 0),
            },
            &[Instruction::ScheduleStep {
                step: TriggerStep::EndCombat,
                relation: CastRelation::Any,
                ability: 1,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

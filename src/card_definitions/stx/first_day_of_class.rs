pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::CreatureEntry,
                ability: 0,
                once: false,
            },
            Instruction::Learn,
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Entering,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Entering,
                keywords: Keywords::HASTE,
            },
        ],
    }],
    ..CardRules::EMPTY
};

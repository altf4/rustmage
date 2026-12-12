// Typed implementation from the pinned Oracle and XMage sources.
const COUNTER: Instruction = Instruction::PutCounters {
    subject: Subject::Source,
    kind: CounterKind::PlusOne,
    amount: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::LifeGained {
                first_only: false,
                own_turn: true,
            },
            targets: TargetPlan::NONE,
            program: &[COUNTER],
        },
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::YourTurn,
                event: &TriggerCondition::LifeLost {
                    relation: CastRelation::You,
                },
            },
            targets: TargetPlan::NONE,
            program: &[COUNTER],
        },
    ],
    ..CardRules::EMPTY
};

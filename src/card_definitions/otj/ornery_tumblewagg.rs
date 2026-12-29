// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksWhileSaddled,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::DoubleCounterKind {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
            }],
        },
    ],
    activated: &[ActivatedAbility::saddle::<2>()],
    ..CardRules::EMPTY
};

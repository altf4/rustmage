pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::YOURS
            }),
        ),
        program: &[
            Instruction::ReturnToHandOrSkip { skip: 1 },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 2,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

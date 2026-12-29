// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::IfSubjectCounterAtLeast {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                minimum: 3,
                skip: 1,
            },
            Instruction::TransformSource,
        ],
    }],
    ..CardRules::EMPTY
};

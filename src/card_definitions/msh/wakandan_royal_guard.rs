pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter {
                    other: true,
                    subtype: Some("Hero"),
                    ..CreatureFilter::ANY
                },
                skip: 2,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::Skip(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
        ],
    }],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};

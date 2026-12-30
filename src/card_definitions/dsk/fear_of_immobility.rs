pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter::OPPONENTS,
                skip: 1,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
        ],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 3),
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter::YOURS,
                skip: 1,
            },
            Instruction::draw(2),
        ],
    }],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[
            Instruction::IfSubjectSubtype {
                subject: Subject::Targets,
                subtype: "Soldier",
                skip: 3,
            },
            Instruction::RETURN_TO_HAND,
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::Skip(1),
            Instruction::RETURN_TO_HAND,
        ],
    }],
    ..CardRules::EMPTY
};

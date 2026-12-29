pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::DOUBLE_STRIKE.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[
            Instruction::IfSubjectSuspected {
                subject: Subject::Targets,
                skip: 2,
            },
            Instruction::EXILE,
            Instruction::Skip(1),
            Instruction::Suspect {
                subject: Subject::Targets,
            },
        ],
    }],
    ..CardRules::EMPTY
};

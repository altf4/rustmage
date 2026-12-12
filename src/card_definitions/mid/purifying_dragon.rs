pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::DefendingCreature)),
        program: &[
            Instruction::IfSubjectSubtype {
                subject: Subject::Targets,
                subtype: "Zombie",
                skip: 2,
            },
            Instruction::Damage(2),
            Instruction::Skip(1),
            Instruction::Damage(1),
        ],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksWithOneCompanion,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::SetBaseStats {
                subject: Subject::Entering,
                power: Some(4),
                toughness: Some(3),
            },
        ],
    }],
    ..CardRules::EMPTY
};

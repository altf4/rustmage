pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::RemoveKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            },
        ],
    }],
    ..CardRules::EMPTY
};

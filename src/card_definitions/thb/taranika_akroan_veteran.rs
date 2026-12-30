pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[
            Instruction::Untap(Subject::Targets),
            Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(4),
                toughness: Some(4),
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            },
        ],
    }],
    ..CardRules::EMPTY
};

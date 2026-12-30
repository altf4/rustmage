pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::HEXPROOF,
        }],
    }],
    keywords: Keywords::FLYING.union(Keywords::FLASH),
    ..CardRules::EMPTY
};

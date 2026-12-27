pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::RemoveKeywords {
            subject: Subject::Entering,
            keywords: Keywords::FIRST_STRIKE,
        }],
    }],
    ..CardRules::EMPTY
};

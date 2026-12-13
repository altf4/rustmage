pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::TreasureManaSpent(&TriggerCondition::SelfEnters),
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::FIRST_STRIKE.union(Keywords::HASTE),
        }],
    }],

    ..CardRules::EMPTY
};

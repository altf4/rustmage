pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::grow(Subject::Targets, -2, -2),
            Instruction::RemoveAllCounters,
        ],
    }],
    ..CardRules::EMPTY
};

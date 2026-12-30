pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::grow(Subject::Targets, -2, -2)],
    }],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};

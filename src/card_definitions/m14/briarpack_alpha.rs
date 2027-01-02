pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::grow(Subject::Targets, 2, 2)],
    }],
    ..CardRules::EMPTY
};

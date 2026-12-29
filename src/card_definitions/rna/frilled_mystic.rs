pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::SPELL),
        program: &[Instruction::May { skip: 1 }, Instruction::Counter],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::FLASH.union(Keywords::DEFENDER),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};

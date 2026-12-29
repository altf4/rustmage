pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(object(0)),
        program: &[Instruction::May { skip: 1 }, Instruction::TapOrUntap],
    }],
    ..CardRules::EMPTY
};

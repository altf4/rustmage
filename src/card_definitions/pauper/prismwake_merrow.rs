pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(object(0)),
        program: &[Instruction::ChooseTargetColorsUntilEndTurn],
    }],
    ..CardRules::EMPTY
};

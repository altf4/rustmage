pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::TreasureManaSpent(&TriggerCondition::SelfEnters),
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],

    ..CardRules::EMPTY
};

// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureAttacksAlone,
        &[Instruction::investigate(Card(5296), 1)],
    )],
    ..CardRules::EMPTY
};

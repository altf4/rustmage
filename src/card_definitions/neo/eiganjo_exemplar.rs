pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacksAlone(&["Samurai", "Warrior"]),
        &[Instruction::grow(Subject::Entering, 1, 1)],
    )],
    ..CardRules::EMPTY
};

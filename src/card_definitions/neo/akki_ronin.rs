pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacksAlone(&["Samurai", "Warrior"]),
        &Instruction::may_discard_to_draw(1, 1),
    )],
    ..CardRules::EMPTY
};

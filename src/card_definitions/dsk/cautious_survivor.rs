pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SURVIVAL,
        &[Instruction::gain_life(2)],
    )],
    ..CardRules::EMPTY
};

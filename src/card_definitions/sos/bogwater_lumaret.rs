pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SELF_OR_YOUR_CREATURE_ENTERS,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

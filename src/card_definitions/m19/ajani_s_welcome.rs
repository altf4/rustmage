pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_CREATURE_ENTERS,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

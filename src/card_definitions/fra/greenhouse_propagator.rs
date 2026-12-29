pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[Instruction::gain_life(1)],
    )],
    activated: &[ActivatedAbility::TAP_GREEN],
    ..CardRules::EMPTY
};

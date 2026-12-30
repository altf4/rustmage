pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[Instruction::gain_life(1)],
    )],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};

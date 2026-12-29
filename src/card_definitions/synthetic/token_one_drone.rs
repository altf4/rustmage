pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfLeaves,
        &[Instruction::lose_and_gain_life(2)],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesTapped,
        &[Instruction::lose_and_gain_life(1)],
    )],
    ..CardRules::EMPTY
};

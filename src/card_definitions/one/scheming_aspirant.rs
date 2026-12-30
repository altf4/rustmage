pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Proliferated(CastRelation::You),
        &[Instruction::lose_and_gain_life(2)],
    )],
    ..CardRules::EMPTY
};

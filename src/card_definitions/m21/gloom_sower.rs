pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlockedByCreature,
        &[
            Instruction::LoseLife(PlayerSet::EventObjectController, AmountValue::Fixed(2)),
            Instruction::gain_life(2),
        ],
    )],
    ..CardRules::EMPTY
};

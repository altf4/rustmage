pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::Draw(PlayerSet::Controller, AmountValue::DamageEventAmount),
            Instruction::discard(1),
        ],
    )],
    ..CardRules::EMPTY
};

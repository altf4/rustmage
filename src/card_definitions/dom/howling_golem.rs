pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksOrBlocks,
        &[Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1))],
    )],
    ..CardRules::EMPTY
};

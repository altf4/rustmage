pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SELF_OR_YOUR_ENCHANTMENT_ENTERS,
        &[Instruction::discard_from(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};

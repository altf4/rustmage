pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::Proliferate(AmountValue::Fixed(1))],
    )],
    ..CardRules::EMPTY
};

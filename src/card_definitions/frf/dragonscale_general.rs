pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::Bolster(AmountValue::Stat(
            StatValue::CONTROLLER_TAPPED_CREATURES,
        ))],
    )],
    ..CardRules::EMPTY
};

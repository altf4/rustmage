pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Stat(StatValue::CONTROLLER_TAPPED_CREATURES),
        )],
    )],
    ..CardRules::EMPTY
};

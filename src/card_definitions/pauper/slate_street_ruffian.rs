pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlocked,
        &[Instruction::discard_from(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};

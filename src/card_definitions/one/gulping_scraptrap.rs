pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrDies,
        &[Instruction::Proliferate(AmountValue::Fixed(1))],
    )],
    ..CardRules::EMPTY
};

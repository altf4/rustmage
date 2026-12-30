pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras::TRANSFORMING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDies,
        &[Instruction::ReturnDepartedSourceTransformedUnderControl],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersIfCast,
        &[Instruction::Discover(AmountValue::Fixed(3))],
    )],
    ..CardRules::EMPTY
};

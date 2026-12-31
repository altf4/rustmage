pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDies,
        &[Instruction::Bolster(AmountValue::Fixed(2))],
    )],
    ..CardRules::EMPTY
};

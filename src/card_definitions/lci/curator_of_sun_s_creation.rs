pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::DiscoveredYou),
        &[Instruction::Discover(AmountValue::DiscoverEventAmount)],
    )],
    ..CardRules::EMPTY
};

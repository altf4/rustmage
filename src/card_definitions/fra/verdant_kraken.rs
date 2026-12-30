// Pinned Oracle and XMage behavior; gated pending integration and rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_UPKEEP,
        &[Instruction::create_tokens(Card(5454), 1)],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamagedAtLeast(3),
        &[Instruction::create_tokens(Card(5296), 1)],
    )],
    ..CardRules::EMPTY
};

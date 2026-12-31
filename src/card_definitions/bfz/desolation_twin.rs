pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[Instruction::create_tokens(Card(18692), 1)],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrDies,
        &[Instruction::create_tokens(Card(5246), 1)],
    )],
    ..CardRules::EMPTY
};

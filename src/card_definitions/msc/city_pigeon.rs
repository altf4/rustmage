pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfLeaves,
        &[Instruction::create_tokens(Card(5246), 1)],
    )],
    ..CardRules::EMPTY
};

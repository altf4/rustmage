pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::create_tokens(Card(5274), 1)],
    )],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};

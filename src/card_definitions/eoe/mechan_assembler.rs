pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::YOUR_OTHER_ARTIFACT_ENTERS),
        &[Instruction::create_tokens(Card(5309), 1)],
    )],
    ..CardRules::EMPTY
};

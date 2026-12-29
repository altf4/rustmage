// Directly authored from pinned Oracle and XMage; pending focused validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::ScryOrSurveil),
        &[Instruction::create_tokens(Card(5266), 1)],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};

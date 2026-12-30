pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtDamageToPlaneswalker,
        &[Instruction::destroy_permanent(Subject::DamageRecipient)],
    )],
    ..CardRules::EMPTY
};

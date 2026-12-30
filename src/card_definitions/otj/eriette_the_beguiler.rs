pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledAuraAttachesToOpponentNonland,
        &[Instruction::GainControlWhileEventAuraAttached],
    )],
    ..CardRules::EMPTY
};

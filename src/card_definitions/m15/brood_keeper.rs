pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AuraAttachesToSource,
        &[Instruction::create_tokens(
            Card::from_catalogue_id(11894),
            1,
        )],
    )],
    ..CardRules::EMPTY
};

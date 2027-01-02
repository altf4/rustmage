pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledInstantSorceryDealsDamage,
        &[Instruction::create_tokens(
            Card::from_catalogue_id(20088),
            2,
        )],
    )],
    ..CardRules::EMPTY
};

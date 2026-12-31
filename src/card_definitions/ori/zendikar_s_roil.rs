pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::create_tokens(
            Card::from_catalogue_id(18869),
            1,
        )],
    )],
    ..CardRules::EMPTY
};

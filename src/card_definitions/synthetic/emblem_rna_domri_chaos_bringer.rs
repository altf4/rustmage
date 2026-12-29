pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_END_STEP,
        &[Instruction::create_tokens(
            Card::from_catalogue_id(11424),
            1,
        )],
    )],
    ..CardRules::EMPTY
};

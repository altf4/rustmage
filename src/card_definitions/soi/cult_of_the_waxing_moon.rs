pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledNonHumanCreatureTransforms,
        &[Instruction::create_tokens(Card::from_catalogue_id(5412), 1)],
    )],
    ..CardRules::EMPTY
};

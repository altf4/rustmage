pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentTargetsControlledCreature,
        &[Instruction::create_tapped_tokens(
            Card::from_catalogue_id(6008),
            1,
        )],
    )],
    ..CardRules::EMPTY
};

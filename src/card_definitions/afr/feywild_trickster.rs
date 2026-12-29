pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YouRolledDice,
        &[Instruction::create_tokens(Card::from_catalogue_id(8682), 1)],
    )],

    ..CardRules::EMPTY
};

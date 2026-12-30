pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    )],

    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_OTHER_CREATURE_DIES),
        &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            nontoken: true,
            modified: true,
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        &[Instruction::create_tokens(Card::from_catalogue_id(7492), 1)],
    )],
    ..CardRules::EMPTY
};

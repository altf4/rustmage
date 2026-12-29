pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDeparture(DepartureRule {
            nontoken: true,
            ..DepartureRule::YOUR_CREATURE_DIES
        })),
        &[Instruction::create_tokens(Card(5296), 1)],
    )],
    ..CardRules::EMPTY
};

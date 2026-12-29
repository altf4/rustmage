pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            nontoken: true,
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        &[
            Instruction::damage_players(PlayerSet::Controller, 1),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};

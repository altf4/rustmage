pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subtypes: &["Goblin"],
            ..DepartureRule::YOUR_OTHER_CREATURE_DIES
        }),
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};

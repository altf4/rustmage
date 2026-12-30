pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subtypes: &["Goblin"],
            ..DepartureRule::YOUR_OTHER_PERMANENT_DIES
        },
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};

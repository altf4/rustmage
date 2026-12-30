pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::YOUR_CREATURE_DIES.nontoken(),
        &[
            Instruction::damage_players(PlayerSet::Controller, 1),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};

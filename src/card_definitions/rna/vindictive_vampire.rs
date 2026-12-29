// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_OTHER_CREATURE_DIES),
        &[
            Instruction::damage_players(PlayerSet::Opponent, 1),
            Instruction::gain_life(1),
        ],
    )],
    ..CardRules::EMPTY
};

// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    // Disjoint predicates select the printed ability's branch at the event.
    // Only one packet exists per death; no extra death facts live in game state.
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                attacking: Some(true),
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                attacking: Some(false),
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            &[Instruction::damage_players(PlayerSet::Opponent, 1)],
        ),
    ],
    ..CardRules::EMPTY
};

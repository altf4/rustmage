pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::RequireOpposingAttacksUntilNextTurn]),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                attacking: Some(true),
                ..DepartureRule::CREATURE_DIES
            }),
            &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

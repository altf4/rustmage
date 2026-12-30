pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::RequireOpposingAttacksUntilNextTurn]),
        TriggeredAbility::on_departure(
            DepartureRule {
                attacking: Some(true),
                ..DepartureRule::CREATURE_DIES
            },
            &[Instruction::lose_and_gain_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};

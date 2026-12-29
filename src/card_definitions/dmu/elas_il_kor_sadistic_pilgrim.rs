pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
            &[Instruction::gain_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_OTHER_CREATURE_DIES),
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(1),
            )],
        ),
    ],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDepartureBatch(
            DepartureRule::YOUR_OTHER_CREATURE_DIES,
        )),
        &[Instruction::lose_and_gain_life(2)],
    )],
    ..CardRules::EMPTY
};

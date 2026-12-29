pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
        &[Instruction::scry(1)],
    )],
    ..CardRules::EMPTY
};

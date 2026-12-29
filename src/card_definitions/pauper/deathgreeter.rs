pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::OTHER_CREATURE_DIES),
        &[Instruction::may(1), Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

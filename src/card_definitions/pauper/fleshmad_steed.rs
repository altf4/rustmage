pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::OTHER_CREATURE_DIES),
        &[Instruction::Tap(Subject::Source)],
    )],
    ..CardRules::EMPTY
};

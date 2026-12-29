pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras::TRANSFORMING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_OTHER_CREATURE_DIES),
        &[Instruction::TransformSource],
    )],
    ..CardRules::EMPTY
};

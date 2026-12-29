pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDepartureBatch(DepartureRule::OTHER_CREATURE_DIES),
        &[Instruction::scry(1)],
    )],
    ..CardRules::EMPTY
};

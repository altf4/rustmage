pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::OTHER_CREATURE_DIES),
        &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};

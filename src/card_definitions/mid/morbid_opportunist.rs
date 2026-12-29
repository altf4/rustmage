pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDepartureBatch(
            DepartureRule::OTHER_CREATURE_DIES,
        )),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

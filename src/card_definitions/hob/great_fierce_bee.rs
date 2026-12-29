pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDepartureBatch(DepartureRule::OTHER_CREATURE_DIES),
        targets: TargetPlan::NONE,
        program: &[Instruction::scry(1)],
    }],
    ..CardRules::EMPTY
};

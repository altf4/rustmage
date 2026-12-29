pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
        targets: TargetPlan::NONE,
        program: &[Instruction::scry(1)],
    }],
    ..CardRules::EMPTY
};

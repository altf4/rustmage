pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule::OTHER_CREATURE_DIES),
        targets: TargetPlan::NONE,
        program: &[Instruction::Tap(Subject::Source)],
    }],
    ..CardRules::EMPTY
};

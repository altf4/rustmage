pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1), Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};

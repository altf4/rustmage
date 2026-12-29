pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule::CREATURE_DIES),
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(1))],
    }],
    ..CardRules::EMPTY
};

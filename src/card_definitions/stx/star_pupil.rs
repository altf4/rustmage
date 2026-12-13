pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::PutSourceCountersOnTargets],
    }],
    enters: InitialCounters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    ..CardRules::EMPTY
};

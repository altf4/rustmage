pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::TRAINING,
        TriggeredAbility {
            condition: TriggerCondition::SelfDiesWithCounters,
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::PutEventCountersOnTargets],
        },
    ],
    ..CardRules::EMPTY
};

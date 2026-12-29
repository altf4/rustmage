pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::ARTIFACT),
        program: &[
            Instruction::may(1),
            Instruction::put_counters(Subject::Targets, CounterKind::Charge, 1),
        ],
    }],
    ..CardRules::EMPTY
};

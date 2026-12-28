pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Creature),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::put_counters(Subject::Targets, CounterKind::MinusOne, 1),
        ],
    }],
    ..CardRules::EMPTY
};

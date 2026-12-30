pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::MinusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};

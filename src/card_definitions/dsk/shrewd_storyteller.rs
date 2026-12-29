pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SURVIVAL,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};

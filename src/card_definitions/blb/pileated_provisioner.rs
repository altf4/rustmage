pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
        }),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};

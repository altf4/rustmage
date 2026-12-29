pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::PermanentPutIntoGraveyardThisTurn,
                skip: 1,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    }],
    ..CardRules::EMPTY
};

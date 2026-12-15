pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutRandomMissingCounter(&[
            CounterKind::Flying,
            CounterKind::FirstStrike,
            CounterKind::Deathtouch,
            CounterKind::Hexproof,
            CounterKind::Lifelink,
            CounterKind::Menace,
            CounterKind::Reach,
            CounterKind::Trample,
            CounterKind::Vigilance,
            CounterKind::PlusOne,
        ])],
    }],
    ..CardRules::EMPTY
};

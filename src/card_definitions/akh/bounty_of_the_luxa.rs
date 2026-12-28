// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Main1,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfSubjectHasCounter {
                subject: Subject::Source,
                kind: CounterKind::Flood,
                skip: 3,
            },
            Instruction::RemoveAllSourceCounters(CounterKind::Flood),
            Instruction::AddMana(ManaProduction::Fixed([0, 1, 0, 0, 1, 1])),
            Instruction::Skip(2),
            Instruction::put_counters(Subject::Source, CounterKind::Flood, 1),
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};

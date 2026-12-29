// Oracle and pinned XMage reviewed. Formidable is checked when attackers are declared.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
            event: &TriggerCondition::YouAttack,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::Untap(Subject::Source),
        ],
    }],
    ..CardRules::EMPTY
};

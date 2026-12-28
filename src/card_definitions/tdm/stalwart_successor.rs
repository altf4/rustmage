// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureCountersPlaced { first_only: true },
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Entering,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};

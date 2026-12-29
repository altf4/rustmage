// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureAttacksAlone,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Entering, CounterKind::PlusOne, 1),
            Instruction::ArrangeLibrary {
                player: PlayerSet::Controller,
                operation: LibraryArrangement::Surveil,
                amount: AmountValue::EventObjectTotalCounters,
            },
        ],
    }],
    ..CardRules::EMPTY
};

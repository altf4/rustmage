// Directly authored from pinned Oracle and XMage; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[
            Instruction::If {
                guard: StepGuard::ScriedOrSurveilledThisTurn,
                skip: 2,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, 1, 1),
        ],
    }],
    ..CardRules::EMPTY
};

// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::IfSubjectHasCounter {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
                skip: 2,
            },
            Instruction::May { skip: 1 },
            Instruction::RemoveCountersOfKind {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
                amount: AmountValue::Fixed(1),
            },
        ],
    ),
    ..CardRules::EMPTY
};

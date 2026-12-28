// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
            Instruction::IfSubjectHasCounter {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
                skip: 2,
            },
            Instruction::May { skip: 1 },
            Instruction::RemoveCounter {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
            },
        ],
    ),
    ..CardRules::EMPTY
};

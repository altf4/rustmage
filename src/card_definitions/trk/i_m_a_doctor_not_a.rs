// Complete pinned Oracle and XMage ImADoctorNotA class.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::Untap,
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::ChangeCreatureTypesUntilEndTurn {
                subject: Subject::Targets,
                types: &["Doctor"],
                additional: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};

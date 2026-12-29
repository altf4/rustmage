const OPPOSING_CREATURE: TargetRule = TargetRule::OPPOSING_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(OPPOSING_CREATURE),
        ]),
        &[
            Instruction::IfSubjectSubtype {
                subject: Subject::Targets,
                subtype: "Mount",
                skip: 2,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::power_damage(&[0], 1),
        ],
    ),
    ..CardRules::EMPTY
};

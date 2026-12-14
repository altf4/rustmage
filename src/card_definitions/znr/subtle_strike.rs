const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Creature);
const SHRINK: Instruction = Instruction::Grow {
    subject: Subject::Targets,
    power: -1,
    toughness: -1,
};
const COUNTER: Instruction = Instruction::PutCounters {
    subject: Subject::Targets,
    kind: CounterKind::PlusOne,
    amount: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Shrink a creature",
            targets: TargetPlan::Single(CREATURE),
            program: &[SHRINK],
        },
        SpellMode {
            text: "Add a creature counter",
            targets: TargetPlan::Single(CREATURE),
            program: &[COUNTER],
        },
        SpellMode {
            text: "Shrink and add a creature counter",
            targets: TargetPlan::Groups(&[CREATURE, CREATURE]),
            program: &[SHRINK, Instruction::SelectGroup(1), COUNTER],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

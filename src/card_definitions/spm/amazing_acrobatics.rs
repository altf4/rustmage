pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target spell.",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Tap one or two target creatures.",
            targets: TargetPlan::between(1, 2, TargetRule::CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::SPELL),
                TargetSpec::between(1, 2, TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::Counter,
                Instruction::SelectGroup(1),
                Instruction::Tap(Subject::Targets),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

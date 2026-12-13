pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Intimidate Them",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 2,
            }),
            program: &[Instruction::PreventTargetsBlockingThisTurn],
        },
        SpellMode {
            text: "Fend Them Off",
            targets: one(TargetRule::Creature),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: 3,
                toughness: 1,
            }],
        },
    ]),

    ..CardRules::EMPTY
};

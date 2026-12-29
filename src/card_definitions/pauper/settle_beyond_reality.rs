pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target creature you don't control.",
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::Exile],
        },
        SpellMode {
            text: "Exile target creature you control, then return it under its owner's control.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            }],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
                TargetSpec::one(TargetRule::YOUR_CREATURE),
            ]),
            program: &[
                Instruction::Exile,
                Instruction::SelectGroup(1),
                Instruction::BlinkImmediately {
                    counter: None,
                    tapped: false,
                },
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

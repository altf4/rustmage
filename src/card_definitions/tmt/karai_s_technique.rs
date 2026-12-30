// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets +3/+3 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 3, 3)],
        },
        SpellMode {
            text: "Target creature gets -3/-3 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, -3, -3)],
        },
        SpellMode {
            text: "Choose both.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::grow(Subject::Targets, 3, 3),
                Instruction::SelectGroup(1),
                Instruction::grow(Subject::Targets, -3, -3),
            ],
        },
    ]),
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(
            0,
            &[ChoiceColor::White, ChoiceColor::Black],
        )],
        ..CardExtras::EMPTY
    },
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

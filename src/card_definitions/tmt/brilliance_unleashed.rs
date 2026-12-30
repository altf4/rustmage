// Complete direct typed Oracle/XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 5 damage to target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(5)],
        },
        SpellMode {
            text: "Return target artifact card from your graveyard; a noncreature card returns as a 3/3 Robot with flying.",
            targets: one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
            program: &[Instruction::ReturnArtifactAsRobot],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::damage(5),
                Instruction::SelectGroup(1),
                Instruction::ReturnArtifactAsRobot,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

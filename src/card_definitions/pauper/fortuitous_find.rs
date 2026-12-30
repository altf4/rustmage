pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target artifact card from your graveyard to your hand.",
            targets: one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Return target creature card from your graveyard to your hand.",
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
                TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            ]),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

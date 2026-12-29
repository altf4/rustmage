pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target creature card from your graveyard to your hand.",
            targets: one(TargetRule::in_your_graveyard(1)),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Return target artifact card from your graveyard to your hand.",
            targets: one(TargetRule::in_your_graveyard(16)),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::in_your_graveyard(1)),
                TargetSpec::one(TargetRule::in_your_graveyard(16)),
            ]),
            program: &[
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

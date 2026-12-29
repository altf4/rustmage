pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target creature spell.",
            targets: one(TargetRule::spell(1)),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Return target creature card from your graveyard to your hand.",
            targets: one(TargetRule::in_your_graveyard(1)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::spell(1)),
                TargetSpec::one(TargetRule::in_your_graveyard(1)),
            ]),
            program: &[
                Instruction::Counter,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

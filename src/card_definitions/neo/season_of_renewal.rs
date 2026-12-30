pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target creature card.",
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Return target enchantment card.",
            targets: one(TargetRule::in_your_graveyard(ENCHANTMENT_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Return a creature card and an enchantment card.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND)),
                TargetSpec::one(TargetRule::in_your_graveyard(ENCHANTMENT_KIND)),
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

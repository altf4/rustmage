pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile a creature or planeswalker",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Return a creature or planeswalker card",
            targets: one(TargetRule::in_your_graveyard(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Exile and return",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE_OR_PLANESWALKER),
                TargetSpec::one(TargetRule::in_your_graveyard(
                    CREATURE_KIND | PLANESWALKER_KIND,
                )),
            ]),
            program: &[
                Instruction::EXILE,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    extras: &CardExtras {
        cast_mode_requirements: &[(
            2,
            StatValue::ControlsEachPermanentType(ARTIFACT_KIND | ENCHANTMENT_KIND),
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

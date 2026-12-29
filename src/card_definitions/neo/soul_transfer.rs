pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile a creature or planeswalker",
            targets: one(object(1 | PLANESWALKER_KIND)),
            program: &[Instruction::Exile],
        },
        SpellMode {
            text: "Return a creature or planeswalker card",
            targets: one(TargetRule::in_your_graveyard(1 | PLANESWALKER_KIND)),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Exile and return",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(object(1 | PLANESWALKER_KIND)),
                TargetSpec::one(TargetRule::in_your_graveyard(1 | PLANESWALKER_KIND)),
            ]),
            program: &[
                Instruction::Exile,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    extras: &CardExtras {
        cast_mode_requirements: &[(2, StatValue::ControlsEachPermanentType(16 | 32))],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

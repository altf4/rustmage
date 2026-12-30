const NONLAND: TargetRule = TargetRule::NONLAND_PERMANENT;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Library",
            targets: one(NONLAND),
            program: &[Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom)],
        },
        SpellMode {
            text: "Hand",
            targets: one(NONLAND),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Library and hand",
            targets: TargetPlan::Groups(&[TargetSpec::one(NONLAND), TargetSpec::one(NONLAND)]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom),
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

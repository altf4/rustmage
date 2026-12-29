const CREATURE: TargetSpec = TargetSpec::one(TargetRule::CREATURE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Put target creature on top of its owner's library",
            targets: TargetPlan::Single(CREATURE),
            program: &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
        },
        SpellMode {
            text: "Return target creature to its owner's hand",
            targets: TargetPlan::Single(CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Put a creature on top of its owner's library and return a creature to its owner's hand",
            targets: TargetPlan::Groups(&[CREATURE, CREATURE]),
            program: &[
                Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

// Direct typed behavior from the full pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::OwnerLibrary(OwnerLibraryChoice::SecondOrBottom),
            Instruction::SelectGroup(1),
            Instruction::connive(Subject::Targets, 1),
        ],
    ),
    ..CardRules::EMPTY
};

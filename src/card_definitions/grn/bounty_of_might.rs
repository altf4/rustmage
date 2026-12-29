// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[
            Instruction::grow(Subject::Targets, 3, 3),
            Instruction::SelectGroup(1),
            Instruction::grow(Subject::Targets, 3, 3),
            Instruction::SelectGroup(2),
            Instruction::grow(Subject::Targets, 3, 3),
        ],
    ),
    ..CardRules::EMPTY
};

// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::grow(Subject::Targets, -3, -3),
            Instruction::SelectGroup(1),
            Instruction::mill(PlayerSet::Targeted, 3),
        ],
    ),
    ..CardRules::EMPTY
};

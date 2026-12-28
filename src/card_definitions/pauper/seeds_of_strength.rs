pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::SelectGroup(1),
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::SelectGroup(2),
            Instruction::grow(Subject::Targets, 1, 1),
        ],
    ),
    ..CardRules::EMPTY
};

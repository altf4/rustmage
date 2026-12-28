pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[
            Instruction::grow(Subject::Targets, -3, 0),
            Instruction::SelectGroup(1),
            Instruction::grow(Subject::Targets, 0, -3),
        ],
    ),
    ..CardRules::EMPTY
};

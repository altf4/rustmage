const OPPOSING_CREATURE: TargetRule = TargetRule::OPPOSING_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(OPPOSING_CREATURE),
        ]),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::SelectGroup(1),
            Instruction::grow(Subject::Targets, -1, -1),
        ],
    ),
    ..CardRules::EMPTY
};

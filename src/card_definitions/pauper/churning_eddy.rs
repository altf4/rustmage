pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::LAND),
        ]),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    ..CardRules::EMPTY
};

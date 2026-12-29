pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::your_permanent(0)),
            TargetSpec::one(TargetRule::opposing_permanent(0)),
        ]),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    ..CardRules::EMPTY
};

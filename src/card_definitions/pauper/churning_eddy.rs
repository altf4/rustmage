pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(object(2)),
        ]),
        &[
            Instruction::ReturnToHand,
            Instruction::SelectGroup(1),
            Instruction::ReturnToHand,
        ],
    ),
    ..CardRules::EMPTY
};

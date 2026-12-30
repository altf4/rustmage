pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::LAND),
            TargetSpec::up_to(2, TargetRule::CREATURE),
        ]),
        &[
            Instruction::DESTROY,
            Instruction::SelectGroup(1),
            Instruction::prevent_blocking(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};

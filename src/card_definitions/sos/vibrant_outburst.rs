pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::up_to(1, TargetRule::CREATURE),
        ]),
        &[
            Instruction::damage(3),
            Instruction::SelectGroup(1),
            Instruction::Tap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};

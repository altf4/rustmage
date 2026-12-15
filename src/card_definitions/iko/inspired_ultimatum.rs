pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[
            Instruction::GainLife(PlayerSet::Targeted, 5),
            Instruction::SelectGroup(1),
            Instruction::Damage(5),
            Instruction::Draw(PlayerSet::Controller, 5),
        ],
    ),
    ..CardRules::EMPTY
};

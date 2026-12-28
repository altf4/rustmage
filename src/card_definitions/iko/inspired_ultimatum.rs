pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(5)),
            Instruction::SelectGroup(1),
            Instruction::damage(5),
            Instruction::draw(5),
        ],
    ),
    ..CardRules::EMPTY
};

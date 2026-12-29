pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::SelectGroup(1),
            Instruction::connive(Subject::Targets, 1),
        ],
    ),
    ..CardRules::EMPTY
};

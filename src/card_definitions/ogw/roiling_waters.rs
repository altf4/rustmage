pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(2, TargetRule::OPPOSING_CREATURE),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};

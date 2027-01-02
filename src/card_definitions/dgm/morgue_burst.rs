pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[
            Instruction::RETURN_TO_HAND_COUNTED,
            Instruction::if_any_counted(2),
            Instruction::SelectGroup(1),
            Instruction::DamageByTargetPower { power_group: 0 },
        ],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
        ]),
        &[Instruction::DamageByGroup { first: 1, other: 1 }],
    ),
    ..CardRules::EMPTY
};

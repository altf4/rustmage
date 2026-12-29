pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::PLAYER,
                object(PLANESWALKER_KIND),
            ])),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[Instruction::DamageByGroup { first: 3, other: 3 }],
    ),
    ..CardRules::EMPTY
};

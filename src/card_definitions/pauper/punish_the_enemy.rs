pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: false,
                },
                object(64),
            ])),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[Instruction::DamageByGroup { first: 3, other: 3 }],
    ),
    ..CardRules::EMPTY
};

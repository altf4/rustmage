pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: false,
                },
                object(64),
            ])),
        ]),
        &[Instruction::DamageByGroup { first: 1, other: 1 }],
    ),
    ..CardRules::EMPTY
};

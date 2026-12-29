pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::PLAYER,
                object(PLANESWALKER_KIND),
            ])),
        ]),
        &[
            Instruction::DamageByGroup { first: 2, other: 2 },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};

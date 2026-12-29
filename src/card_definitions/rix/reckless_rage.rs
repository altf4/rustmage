pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            TargetSpec::one(TargetRule::YOUR_CREATURE),
        ]),
        &[Instruction::DamageByGroup { first: 4, other: 2 }],
    ),
    ..CardRules::EMPTY
};

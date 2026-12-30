pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
            Instruction::create_tokens(Card(5302), 1),
        ],
    ),
    ..CardRules::EMPTY
};

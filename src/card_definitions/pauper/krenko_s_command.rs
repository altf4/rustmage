pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::NONE),
        &[Instruction::CreateTokens {
            token: Card(5324),
            amount: 2,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card(6979),
            amount: 3,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

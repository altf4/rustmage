pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card(6973),
            amount: 4,
            tapped: false,
        }],
    ),

    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(18372),
            amount: AmountValue::ColorsSpent,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

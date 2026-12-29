// Count the controllers of actual returns, including returned creature tokens.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ReturnBattlefieldCountOpposingControllers(&[BattlefieldFilter::CREATURE]),
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5546),
                amount: AmountValue::Multiple {
                    value: &AmountValue::MovedCount,
                    factor: 2,
                },
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};

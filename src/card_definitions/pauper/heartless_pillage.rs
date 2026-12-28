pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::Discard(PlayerSet::Targeted, 2),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::DeclaredAttackersThisTurn),
                minimum: 1,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card(5302),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};

const TEMPORARY: Keywords = Keywords::HASTE.union(Keywords::MENACE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensWithTemporaryKeywords {
                token: Card(7493),
                amount: AmountValue::ChosenX,
                keywords: TEMPORARY,
            },
            Instruction::CreateTokens {
                players: PlayerSet::Opponent,
                token: Card(7493),
                amount: AmountValue::Reduced {
                    value: &AmountValue::ChosenX,
                    by: 1,
                },
                tapped: false,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

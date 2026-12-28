pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Search your library for up to X land cards",
            targets: TargetPlan::NONE,
            program: &[Instruction::SearchScaled {
                spec: SearchSpec::reveal_to_hand(SearchFilter::Land, 0),
                maximum: AmountValue::ChosenX,
            }],
        },
        SpellMode {
            text: "Deal twice X damage to each creature with flying",
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageCreaturesWithKeyword {
                keyword: Keywords::FLYING,
                amount: AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                },
            }],
        },
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

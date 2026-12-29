pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 16)),
        &[
            Instruction::EXILE,
            Instruction::CreateTokens {
                players: PlayerSet::TargetController,
                token: Card::from_catalogue_id(5616),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

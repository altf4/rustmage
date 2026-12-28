pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfSpellWasForetold { skip: 2 },
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(9294),
                amount: AmountValue::ChosenX,
                tapped: false,
            },
            Instruction::Skip(1),
            Instruction::create_tokens(Card::from_catalogue_id(9294), 1),
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 0,
        }),
        foretell_x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::CreateTokens {
                token: Card(6979),
                amount: 4,
                tapped: false,
            },
            Instruction::Skip(1),
            Instruction::CreateTokens {
                token: Card(6979),
                amount: 2,
                tapped: false,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 4,
            ..ManaCost::ZERO
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

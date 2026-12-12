pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(8113),
                amount: 2,
                tapped: false,
            },
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 6,
            colored: [0, 0, 0, 0, 2, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(8112),
            amount: 1,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 6,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

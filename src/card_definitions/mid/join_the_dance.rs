pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5254),
            amount: 2,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 3,
            colored: [1, 0, 0, 0, 1, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

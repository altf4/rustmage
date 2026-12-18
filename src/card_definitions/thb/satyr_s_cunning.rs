pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(10350),
            amount: 1,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 2,
                colored: [0, 0, 0, 1, 0, 0],
            },
            2,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

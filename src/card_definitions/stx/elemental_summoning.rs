pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(8983),
            amount: 1,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 3,
                colored: [0, 1, 0, 1, 0, 0],
            },
            ManaCost {
                generic: 3,
                colored: [0, 2, 0, 0, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

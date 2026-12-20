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
        adventure_parent: Some(Card::from_catalogue_id(10578)),
        cost_alternatives: &[
            ManaCost {
                colored: [3, 0, 0, 0, 1, 0],
                generic: 0,
            },
            ManaCost {
                colored: [2, 0, 0, 0, 2, 0],
                generic: 0,
            },
            ManaCost {
                colored: [1, 0, 0, 0, 3, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 0, 0, 4, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

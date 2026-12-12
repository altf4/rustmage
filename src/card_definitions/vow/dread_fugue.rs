pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[Instruction::RevealHandDiscardAtMost {
            excluded_kinds: 2,
            maximum: 2,
        }],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 2,
                colored: [0, 0, 1, 0, 0, 0],
            },
            x_symbols: 0,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            program: &[Instruction::RevealHandDiscard { excluded_kinds: 2 }],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

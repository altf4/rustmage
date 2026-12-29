pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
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
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::RevealHandDiscard { excluded_kinds: 2 }],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellNotCastFromHand),
        &[Instruction::Counter],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 1,
                colored: [0, 2, 0, 0, 0, 0],
            },
            x_symbols: 0,
            targets: one(TargetRule::Spell),
            program: &[Instruction::Counter],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

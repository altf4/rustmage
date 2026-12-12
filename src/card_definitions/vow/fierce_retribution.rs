pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Attacking,
        }),
        &[Instruction::Destroy],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 5,
                colored: [1, 0, 0, 0, 0, 0],
            },
            x_symbols: 0,
            targets: one(TargetRule::Creature),
            program: &[Instruction::Destroy],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

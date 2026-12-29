pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::White]),
            x_symbols: 0,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::DESTROY],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

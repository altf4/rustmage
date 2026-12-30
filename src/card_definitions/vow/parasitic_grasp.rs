pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Subtype("Human"),
        }),
        &[Instruction::damage(3), Instruction::gain_life(3)],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::Black; 2]),
            x_symbols: 0,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(3), Instruction::gain_life(3)],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

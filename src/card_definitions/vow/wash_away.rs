pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellNotCastFromHand),
        &[Instruction::Counter],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::Blue; 2]),
            x_symbols: 0,
            targets: one(TargetRule::SPELL),
            program: &[Instruction::Counter],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

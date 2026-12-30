pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::draw(3), Instruction::ReduceMaximumHandSize(3)],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]),
            x_symbols: 0,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(3)],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

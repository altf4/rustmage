pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::ReduceMaximumHandSize(3),
        ],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 3,
                colored: [0, 2, 0, 0, 0, 0],
            },
            x_symbols: 0,
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 3)],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::Damage(AmountValue::Stat(StatValue::Count(
                CountFilter::controlled(CREATURE_KIND),
            ))),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            ),
        ],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 0,
                colored: [1, 0, 0, 1, 0, 0],
            },
            x_symbols: 1,
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[
                Instruction::Damage(AmountValue::ChosenX),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::ChosenX),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

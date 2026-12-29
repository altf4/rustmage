pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[
            Instruction::Damage(AmountValue::Stat(StatValue::Count(
                CountFilter::controlled(1),
            ))),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(1))),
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
            targets: one(object(1 | PLANESWALKER_KIND)),
            program: &[
                Instruction::Damage(AmountValue::ChosenX),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::ChosenX),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

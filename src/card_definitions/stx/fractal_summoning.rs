pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokensThenCounters {
            token: Card::from_catalogue_id(5347),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::ChosenX,
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        cost_alternatives: &[
            ManaCost {
                generic: 0,
                colored: [0, 1, 0, 0, 1, 0],
            },
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 0, 2, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

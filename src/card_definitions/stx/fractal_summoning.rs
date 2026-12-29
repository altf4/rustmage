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
            ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

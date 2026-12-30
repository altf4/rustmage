pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfCastFromNonHand { skip: 2 },
            Instruction::CreateTokensThenCounters {
                token: Card(5467),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Fixed(1),
            },
            Instruction::Skip(1),
            Instruction::create_tokens(Card(5467), 1),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

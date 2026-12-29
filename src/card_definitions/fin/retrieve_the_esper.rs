// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfCastFromGraveyard { skip: 2 },
            Instruction::CreateTokensWithCounters {
                token: Card(5532),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Fixed(2),
            },
            Instruction::Skip(1),
            Instruction::create_tokens(Card(5532), 1),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

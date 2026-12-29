// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(1, 2, TargetRule::CREATURE),
        &[Instruction::DistributeCounters {
            total: AmountValue::Fixed(2),
            kind: CounterKind::PlusOne,
        }],
    ),
    extras: &CardExtras {
        beam_me_up_cost: Some(ManaCost {
            generic: 2,
            colored: [1, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

// Adventure face of Elusive Otter; source and Oracle pinned on its parent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::YOUR_CREATURE),
        &[Instruction::DistributeCounters {
            total: AmountValue::ChosenX,
            kind: CounterKind::PlusOne,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(1294)),
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

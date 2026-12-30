// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, TargetRule::YOUR_CREATURE),
        &[Instruction::DistributeCounters {
            total: AmountValue::Fixed(3),
            kind: CounterKind::PlusOne,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(3156)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

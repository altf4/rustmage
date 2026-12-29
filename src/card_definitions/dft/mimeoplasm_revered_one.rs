// Only successful exact exiles add counters/links; copied templates keep their immutable origin.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::LinkedExileCreature {
            ability_origin: None,
        }),
        &[Instruction::CopySourceFromLinkedExile { base: (0, 0) }],
    )],
    extras: &CardExtras {
        x_symbols: 1,
        entry_exile_counters: Some(EntryExileCountersSpec {
            filter: SearchFilter::Creature,
            kind: CounterKind::PlusOne,
            per_card: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

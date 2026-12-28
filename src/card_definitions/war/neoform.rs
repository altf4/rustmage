pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchSacrificedManaValueWithEntryCounters {
            kinds: 1,
            increment: 1,
            counters: &[(CounterKind::PlusOne, 1)],
        }],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

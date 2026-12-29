pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::BasicLand,
            1,
            false,
        ))],
    ),
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 2,
            cost: ManaCost::with_symbols(0, &[ChoiceColor::Green]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

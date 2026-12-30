pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PartitionRevealedLibraryPiles(
            AmountValue::Sum(&[AmountValue::ChosenX, AmountValue::Fixed(1)]),
        )],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PartitionRevealedLibraryPiles(
            AmountValue::Fixed(5),
        )],
    ),
    ..CardRules::EMPTY
};

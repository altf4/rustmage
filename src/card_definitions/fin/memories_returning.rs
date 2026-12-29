pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AlternateRevealedLibraryPicks(5)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(7, &[ChoiceColor::Blue; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

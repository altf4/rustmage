pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::sacrifice(
            PlayerSet::Each,
            SacrificeFilter::CREATURE,
            2,
        )],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Black; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

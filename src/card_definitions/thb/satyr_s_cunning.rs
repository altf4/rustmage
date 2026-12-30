pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(
            Card::from_catalogue_id(10350),
            1,
        )],
    ),
    extras: &CardExtras {
        escape_cost: Some((ManaCost::with_symbols(2, &[ChoiceColor::Red]), 2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

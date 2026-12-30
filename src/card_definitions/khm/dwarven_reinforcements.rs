pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::from_catalogue_id(9300), 2)],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

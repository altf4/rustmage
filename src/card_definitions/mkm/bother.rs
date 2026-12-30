pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5266), 3),
            Instruction::surveil(2),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(1654)),
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::White, ChoiceColor::Blue]),
            ManaCost::with_symbols(4, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

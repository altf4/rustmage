pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::from_catalogue_id(5254), 2)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            3,
            &[ChoiceColor::White, ChoiceColor::Green],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

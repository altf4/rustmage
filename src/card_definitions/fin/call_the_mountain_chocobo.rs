pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Mountain"),
                1,
            )),
            Instruction::create_tokens(Card(5269), 1),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

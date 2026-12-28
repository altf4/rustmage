pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
            targets: TargetPlan::NONE,
            program: &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                1,
            ))],
        },
        SpellMode {
            text: "Proliferate.",
            targets: TargetPlan::NONE,
            program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
        },
    ]),
    ..CardRules::EMPTY
};

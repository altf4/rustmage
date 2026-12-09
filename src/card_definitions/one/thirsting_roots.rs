pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
            targets: TargetPlan::NONE,
            program: &[Instruction::Search(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            })],
        },
        SpellMode {
            text: "Proliferate.",
            targets: TargetPlan::NONE,
            program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
        },
    ]),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Search your library and put a card into your hand",
            targets: TargetPlan::NONE,
            program: &[Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            })],
        },
        SpellMode {
            text: "Put a card you own from outside the game into your hand",
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseOutsideGameCard],
        },
    ]),
    ..CardRules::EMPTY
};
